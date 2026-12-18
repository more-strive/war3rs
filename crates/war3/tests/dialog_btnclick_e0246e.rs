//! E-0246 批 e 弹窗按钮点击面消费验收（MENU-BTNCLICK-W 写码窗，R467）。
//!
//! 消费：批 e 事实①（装配期三钮事件号 0 直挂宿主注册）＋事实③（slot3 帧
//! 比较体 0x6f296580 逐钮↔kind 门链三支）＋事实④（模板消费帧=[+0x190]
//! DialogIcon）。机械锚=`evidence/summaries/e246e-btnkey.txt`（110/110 PASS
//! 双跑同哈希 1233e897…）＋raw 交叉窗（e270n 0x6f296580 窗 112B——门 2 极性
//! `75 62`/`75 59` 双短 jnz→失败支由本套件活档复钉）。模型面
//! `dialog::face::button_click_kind`＋注册记录=`dialog::assembly::
//! CDIALOG_WAR3_BUTTON_REGS`；接线面=`menuflow::mouse::try_click_war3_dialog`
//! （payload=kind、无点击音——键路 slot21 才有 FUN_6f33b500）。

mod common;

use std::path::Path;

use war3::dialog::face::{
    BUTTON_EVENT_NO, DIALOG_ICON_APPLY_CALL_VA, DIALOG_ICON_APPLY_STATION_VA,
};
use war3::fdf::cframe::def_node_from_tree;
use war3::fdf::dfa::Dfa;
use war3::fdf::tree::Definitions;
use war3::fdf::value::ValueFaces;
use war3::glue::popupface::{self, DIALOG_CLOSE_VA, DIALOG_MODE_TEMPLATES};
use war3::glue::screenmgr::GlueMgr;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::pe::PeImage;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

/// 注册原语（FUN_6f0bf020——EventChannel::ControlStandard 单源同值）。
const FN_REGISTER_PRIMITIVE: u32 = 0x6f0b_f020;
/// 模板施加原语（FUN_6f0a62a0——backdrop 装配体单源同值）。
const FN_ICON_APPLY_PRIMITIVE: u32 = 0x6f0a_62a0;
/// 模板表基（0x6f97587c 四指针；[3] 复用 [1] 指针 0x6f975cc4）。
const TEMPLATE_TABLE_VA: u32 = 0x6f97_587c;
/// 模板表 [1]/[3] 共享指针（批 e 事实④：dialogbox-error.blp）。
const TEMPLATE_PTR_1_3: u32 = 0x6f97_5cc4;
/// slot3 帧比较体界（体长 0x74；尾 cc 填充）。
const SLOT3_BODY_BASE: u32 = 0x6f29_6580;
const SLOT3_BODY_LEN: usize = 0x74;
/// slot3 失败支（xor eax,eax; pop ebp; ret 4）。
const SLOT3_FAIL_TAIL: u32 = 0x6f29_65ee;
/// slot3 三 close 站共target（关闭体 FUN_6f28db50）。
const SLOT3_CLOSE_TARGET: u32 = 0x6f28_db50;

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn game_pe() -> Option<PeImage<'static>> {
    let game = std::fs::read(Path::new(INSTALL).join("Game.dll")).ok()?;
    assert_eq!(
        hex(&common::sha256(&game)),
        GAME_DLL_SHA256,
        "Game.dll 身份门"
    );
    let leaked: &'static [u8] = Box::leak(game.into_boxed_slice());
    Some(PeImage::parse(leaked).expect("PE"))
}

fn va_bytes(pe: &PeImage<'_>, va: u32, len: usize) -> Vec<u8> {
    pe.read(pe.va_to_rva(va).expect("VA 可映射"), len)
        .expect("读数")
        .to_vec()
}

fn rel32_target(pe: &PeImage<'_>, call_va: u32) -> u32 {
    let b = va_bytes(pe, call_va, 5);
    assert_eq!(b[0], 0xE8, "call 站 {call_va:#x} 首字节");
    let rel = i32::from_le_bytes([b[1], b[2], b[3], b[4]]);
    (call_va + 5).wrapping_add(rel as u32)
}

/// 事实①：装配期三钮注册站（call 目标/ECX 装载字节/站前 push 三连）。
#[test]
fn fact1_button_register_stations_live_bytes() {
    let Some(pe) = game_pe() else {
        eprintln!("skip-with-reason: 语料缺失");
        return;
    };
    for reg in war3::dialog::assembly::CDIALOG_WAR3_BUTTON_REGS.iter() {
        // 注册 call 站 → FUN_6f0bf020（==EventChannel::ControlStandard 原语）。
        assert_eq!(
            rel32_target(&pe, reg.call_va),
            FN_REGISTER_PRIMITIVE,
            "注册站 {:#x} → 控件标准原语",
            reg.call_va
        );
        assert_eq!(
            FN_REGISTER_PRIMITIVE,
            war3::glue::events::EventChannel::ControlStandard.primitive_va(),
            "注册原语与通道单源同值"
        );
        // ECX 装载站：mov ecx,[esi+member_offset]（8b 8e <disp32>——期望值
        // 按表内偏移拼装，防手抄端序错）。
        let mut expect = vec![0x8b, 0x8e, 0, 0, 0, 0];
        expect[2..6].copy_from_slice(&reg.member_offset.to_le_bytes());
        assert_eq!(
            va_bytes(&pe, reg.ecx_load_va, 6),
            expect,
            "站 {:#x} ECX 装载 [esi+{:#x}]",
            reg.ecx_load_va,
            reg.member_offset
        );
        // 站前 push 三连（右向左：push 1/push esi/push 0——栈顶=第一实参 0）。
        assert_eq!(
            va_bytes(&pe, reg.call_va - 5, 5),
            [0x6a, 0x01, 0x56, 0x6a, 0x00],
            "站 {:#x} push 序 1/esi/0（事件号 0=栈顶）",
            reg.call_va
        );
        assert_eq!(reg.event_no, 0, "注册事件号 0");
        assert_eq!(reg.event_no, BUTTON_EVENT_NO, "BUTTON_EVENT_NO 单源");
        // 绑定槽位↔成员偏移闭环（CDIALOG_WAR3_BINDS 同值）。
        let bind = &war3::dialog::assembly::CDIALOG_WAR3_BINDS[reg.bind_slot];
        let slot = reg.bind_slot;
        assert_eq!(
            bind.member_offset, reg.member_offset,
            "绑定槽 {slot} 偏移同值"
        );
    }
    // 槽位序 OK→Yes→No（+0x194/+0x198/+0x19c）＝按钮组 A/B/C。
    let offs: Vec<u32> = war3::dialog::assembly::CDIALOG_WAR3_BUTTON_REGS
        .iter()
        .map(|r| r.member_offset)
        .collect();
    assert_eq!(offs, [0x194, 0x198, 0x19c]);
}

/// 事实③：slot3 帧比较体全链活档字节（门链含 jcc 极性＋三支＋失败支＋cc）。
#[test]
fn fact3_slot3_body_live_bytes() {
    let Some(pe) = game_pe() else {
        eprintln!("skip-with-reason: 语料缺失");
        return;
    };
    let body = va_bytes(&pe, SLOT3_BODY_BASE, SLOT3_BODY_LEN);
    // 门1：cmp dword [eax+8],0 + 75 62（jnz 失败支——事件码须 0）。
    assert_eq!(&body[0x00..0x03], &[0x55, 0x8b, 0xec], "序言");
    assert_eq!(&body[0x03..0x06], &[0x8b, 0x45, 0x08], "mov eax,[ebp+8]");
    assert_eq!(
        &body[0x06..0x0a],
        &[0x83, 0x78, 0x08, 0x00],
        "门1 cmp [eax+8],0"
    );
    assert_eq!(
        &body[0x0a..0x0c],
        &[0x75, 0x62],
        "门1 jnz 失败支（极性=raw 机械解）"
    );
    // 门2：test byte [ecx+0xb0],3 + 75 59（jnz 失败支——&3==0 可见才过）。
    assert_eq!(
        &body[0x0c..0x13],
        &[0xf6, 0x81, 0xb0, 0x00, 0x00, 0x00, 0x03],
        "门2 test [ecx+0xb0],3"
    );
    assert_eq!(
        &body[0x13..0x15],
        &[0x75, 0x59],
        "门2 jnz 失败支（极性=raw 机械解）"
    );
    // 载荷：mov eax,[eax+0xc]（被点钮帧指针）。
    assert_eq!(&body[0x15..0x18], &[0x8b, 0x40, 0x0c], "载荷 event+0xc");
    // 三支（体序 OK→No→Yes）：比较/kind 装载/flag 装载/close 站。
    assert_eq!(
        &body[0x18..0x1e],
        &[0x3b, 0x81, 0x94, 0x01, 0x00, 0x00],
        "支A cmp [+0x194]"
    );
    assert_eq!(
        &body[0x20..0x25],
        &[0x33, 0xc9, 0x8d, 0x51, 0x01],
        "支A kind0+flag1"
    );
    assert_eq!(
        rel32_target(&pe, SLOT3_BODY_BASE + 0x25),
        SLOT3_CLOSE_TARGET,
        "支A close"
    );
    assert_eq!(
        &body[0x33..0x39],
        &[0x3b, 0x81, 0x9c, 0x01, 0x00, 0x00],
        "支B cmp [+0x19c]"
    );
    assert_eq!(
        &body[0x3b..0x43],
        &[0xb9, 0x02, 0x00, 0x00, 0x00, 0x8d, 0x51, 0xff],
        "支B kind2+flag1"
    );
    assert_eq!(
        rel32_target(&pe, SLOT3_BODY_BASE + 0x43),
        SLOT3_CLOSE_TARGET,
        "支B close"
    );
    assert_eq!(
        &body[0x51..0x57],
        &[0x3b, 0x81, 0x98, 0x01, 0x00, 0x00],
        "支C cmp [+0x198]"
    );
    assert_eq!(
        &body[0x59..0x60],
        &[0xb9, 0x01, 0x00, 0x00, 0x00, 0x8b, 0xd1],
        "支C kind1+flag1"
    );
    assert_eq!(
        rel32_target(&pe, SLOT3_BODY_BASE + 0x60),
        SLOT3_CLOSE_TARGET,
        "支C close"
    );
    assert_eq!(SLOT3_CLOSE_TARGET, DIALOG_CLOSE_VA, "close 目标=关闭体单源");
    // 失败支 + 体界 cc 填充。
    assert_eq!(
        va_bytes(&pe, SLOT3_FAIL_TAIL, 6),
        [0x33, 0xc0, 0x5d, 0xc2, 0x04, 0x00],
        "失败支 xor eax,eax; pop ebp; ret 4"
    );
    assert_eq!(
        va_bytes(&pe, SLOT3_BODY_BASE + SLOT3_BODY_LEN as u32, 4),
        [0xcc, 0xcc, 0xcc, 0xcc],
        "体界 cc 填充"
    );
    // 体内 E8 普查：恰 3 站全→close＝无点击音站（键路 slot21 才有 FUN_6f33b500）。
    let mut call_sites = Vec::new();
    let mut i = 0;
    while i + 5 <= SLOT3_BODY_LEN {
        if body[i] == 0xE8 {
            let rel = i32::from_le_bytes([body[i + 1], body[i + 2], body[i + 3], body[i + 4]]);
            let target = (SLOT3_BODY_BASE + i as u32 + 5).wrapping_add(rel as u32);
            assert_eq!(
                target,
                SLOT3_CLOSE_TARGET,
                "体内 call @{:#x} 全→close",
                SLOT3_BODY_BASE + i as u32
            );
            call_sites.push(SLOT3_BODY_BASE + i as u32);
            i += 5;
        } else {
            i += 1;
        }
    }
    assert_eq!(
        call_sites,
        vec![0x6f29_65a5, 0x6f29_65c3, 0x6f29_65e0],
        "E8 恰 3 站"
    );
}

/// 事实④：模板施加站与消费帧（mov ecx,[edi+0x190]＋call FUN_6f0a62a0＋
/// 模板表 [3] 复用 [1] 指针）。
#[test]
fn fact4_icon_template_apply_live_bytes() {
    let Some(pe) = game_pe() else {
        eprintln!("skip-with-reason: 语料缺失");
        return;
    };
    // 施加站：mov ecx,[edi+0x190]（8b 8f 90 01 00 00——消费帧=[+0x190]）。
    assert_eq!(
        va_bytes(&pe, DIALOG_ICON_APPLY_STATION_VA, 6),
        [0x8b, 0x8f, 0x90, 0x01, 0x00, 0x00],
        "施加站 mov ecx,[edi+0x190]"
    );
    // 施加 call → FUN_6f0a62a0（==backdrop 装配体单源同值）。
    assert_eq!(
        rel32_target(&pe, DIALOG_ICON_APPLY_CALL_VA),
        FN_ICON_APPLY_PRIMITIVE,
        "施加 call → FUN_6f0a62a0"
    );
    assert_eq!(
        FN_ICON_APPLY_PRIMITIVE,
        war3::game_hud::backdrop::BACKDROP_TILE_VARIANT_INSTALL_VA,
        "施加原语与 backdrop 单源同值"
    );
    // 施加实参序（站后 push 四连 6a 01 6a 00 6a 00 6a 00 = P5..P2）。
    assert_eq!(
        va_bytes(&pe, DIALOG_ICON_APPLY_STATION_VA + 6, 8),
        [0x6a, 0x01, 0x6a, 0x00, 0x6a, 0x00, 0x6a, 0x00],
        "施加五参形 (P1=模板串, 0,0,0,1)"
    );
    // 模板表 [3] 复用 [1] 指针（0x6f975cc4）。
    let ptr = |i: u32| {
        let b = va_bytes(&pe, TEMPLATE_TABLE_VA + i * 4, 4);
        u32::from_le_bytes([b[0], b[1], b[2], b[3]])
    };
    assert_eq!(ptr(3), ptr(1), "模板表 [3] 复用 [1] 指针");
    assert_eq!(ptr(1), TEMPLATE_PTR_1_3);
    // 产品面：DIALOG_MODE_TEMPLATES[3]==[1] 同串（error.blp）。
    assert_eq!(DIALOG_MODE_TEMPLATES[3], DIALOG_MODE_TEMPLATES[1]);
    assert_eq!(
        DIALOG_MODE_TEMPLATES[1],
        "ui\\widgets\\glues\\dialogbox-error.blp"
    );
}

/// 真档语料（DialogWar3.fdf 定义树——与 dialog_face_e0246 同口径）。
fn dialog_defs() -> Option<(Dfa, ValueFaces, war3::fdf::tree::TreeCompiler)> {
    let Some(pe) = game_pe() else {
        return None;
    };
    let dfa = Dfa::from_pe(&pe).expect("DFA");
    let faces = ValueFaces::from_pe(&pe).expect("ValueFaces");
    let crypt = CryptTable::new();
    let mut archive = Archive::open(&Path::new(INSTALL).join("war3.mpq")).ok()?;
    let toc = archive
        .read_file(&crypt, b"UI\\FrameDef\\FrameDef.toc")
        .ok()?;
    let mut paths: Vec<String> = std::str::from_utf8(&toc)
        .ok()?
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    paths.extend(
        [
            "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
            "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
            "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
        ]
        .map(str::to_owned),
    );
    let defs = Definitions::from_archive(&mut archive, &crypt, &paths).expect("语料装载");
    Some((dfa, faces, defs.compiler().expect("编译器")))
}

/// GlueMgr 组合：真档单例＋三钮 slot3 分发→close(kind,1)→回投 staging
/// （kind=显示期令牌、payload=kind 常量——批 e 事实③接线闭环）。
#[test]
fn host_button_close_replays_kind_payload() {
    let Some((dfa, faces, compiler)) = dialog_defs() else {
        eprintln!("skip-with-reason: 语料缺失");
        return;
    };
    let mm_name = war3::glue::pageface::page(2)
        .map(|p| p.fdf().to_owned())
        .expect("MM 页登记");
    let mm_node = {
        let t = compiler.build(&mm_name, &dfa, &faces).expect("MM 定义树");
        def_node_from_tree(&t, t.root())
    };
    let dlg_node = {
        let t = compiler
            .build("DialogWar3", &dfa, &faces)
            .expect("对话框树");
        def_node_from_tree(&t, t.root())
    };
    let mut mgr = GlueMgr::new();
    mgr.set_ready();
    mgr.build_screen(2, Some(&mm_node)).expect("MM 构建");
    mgr.switch_screen(2).expect("入场");
    mgr.build_war3_dialog(&dlg_node).expect("单例懒建");
    // 三钮分发（注册事件号 0＋可见态 0→kind {OK=0/Yes=1/No=2}→close(kind,1)）。
    let face = mgr.war3_dialog.as_ref().expect("单例在场");
    let (ok, yes, no) = (
        face.field(2).expect("OK"),
        face.field(3).expect("Yes"),
        face.field(4).expect("No"),
    );
    // 注册记录闭环（批 e 事实①）。
    for (i, frame) in [(0, ok), (1, yes), (2, no)] {
        let reg = face.button_reg(i).expect("注册记录");
        assert_eq!((reg.frame, reg.event_no), (frame, BUTTON_EVENT_NO));
    }
    // 模板施加面（批 e 事实④）：显后记录值面可读。
    for (slot, expect_kind, mode) in [(2u32, 0u32, 0u8), (3, 1, 2), (4, 2, 2)] {
        assert!(
            mgr.show_war3_dialog(mode, "继续吗？", 5, Some(2), 0.0),
            "显示（轮 {slot}）"
        );
        assert_eq!(
            mgr.war3_dialog.as_ref().unwrap().mode_template(),
            Some(DIALOG_MODE_TEMPLATES[mode as usize]),
            "模板施加记录"
        );
        let clicked = mgr
            .war3_dialog
            .as_ref()
            .unwrap()
            .field(slot as usize)
            .unwrap();
        let kind = mgr
            .war3_dialog
            .as_ref()
            .unwrap()
            .button_click_kind(BUTTON_EVENT_NO, clicked, 0)
            .expect("slot3 三支命中");
        assert_eq!(kind, expect_kind, "槽 {slot} → kind {expect_kind}");
        // 门1/门2 负路径（组合面复钉）。
        assert!(
            mgr.war3_dialog
                .as_ref()
                .unwrap()
                .button_click_kind(1, clicked, 0)
                .is_none(),
            "非注册事件码拒"
        );
        let (ev, callback) = mgr.close_war3_dialog(kind, 1);
        let ev = ev.expect("staging 回投（flag=1+callback 在场）");
        assert_eq!(callback, Some(2));
        assert_eq!(ev.kind, 5, "回投 case=显示期令牌 [0x5d]");
        assert_eq!(ev.payload, expect_kind, "staging 载荷=关闭位 ECX=kind 常量");
        assert_eq!(ev.event_key, popupface::DIALOG_CLOSE_EVENT_KEY);
    }
    // 台账：三轮显示/关闭（shown×3/closed×3 全 replayed）。
    let shown = mgr
        .log
        .iter()
        .filter(|e| {
            matches!(
                e,
                war3::glue::screenmgr::ScreenEvent::Ext(
                    war3::glue::screenmgr::ExtEvent::DialogShown { .. }
                )
            )
        })
        .count();
    let closed = mgr
        .log
        .iter()
        .filter(|e| {
            matches!(
                e,
                war3::glue::screenmgr::ScreenEvent::Ext(
                    war3::glue::screenmgr::ExtEvent::DialogClosed { replayed: true, .. }
                )
            )
        })
        .count();
    assert_eq!((shown, closed), (3, 3), "三轮全回投");
}
