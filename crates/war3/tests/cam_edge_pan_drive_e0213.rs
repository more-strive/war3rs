//! E-0213 增补（CAM-EDGE-EV3·battle 台账 R346）边缘滚动方向码分派与双轴
//! 驱动验收套件（CAM-EDGE-W2 2026-12-14；消费窗零 REA job）。
//!
//! 权威面：`docs/evidence/e0213.md` 增补（CAM-EDGE-EV3 R346）①–⑨节＋
//! R339 增补②（FUN_6f343dd0 分派全形/FUN_6f342730 体级）；验收向量：
//! `evidence/summaries/cam-edge-ev3-20261214.txt`（sha256 `36595e01…ec743`，
//! 207/207 PASS 双跑同哈希；S1 cursor 跳表臂字节/S2 位分解与光标支/S3 双轴
//! 驱动体级/S4 MovementModifier/S6 码表/S7 六门链/S8 键盘四臂/S9 vt[3]
//! 直呼站全谱）。钉值机械引用／模型逐句转录；沿留面（sign/θ 数值语义、
//! msg[+8] 写站）显式输入承载不落数值猜测；零 War3.exe 启动/attach、
//! 零视觉判读。

#![allow(dead_code)]

mod common;

use std::path::{Path, PathBuf};

use common::sha256;
use war3::camstate::{
    apply_direction, dir_cursor_id, dispatch_event, drive_va, gameui, keyboard_dir, modifier,
    scroll_arm_gates_pass, scroll_arm_route, slot as drive_slot, worldframe, AxisAction,
    AxisDomain, AxisDrive, CursorArmOutcome, DispatchOutcome, ScrollArmRoute, ScrollCursorState,
    ScrollGates, CODE_TABLE_11B, CURSOR_ARM_BYTES, DIRECTION_CODES, DIR_CURSOR_ID,
    JUMP_SLOT_REJECT, JUMP_SLOT_SCROLL, JUMP_TABLE_ITEMS, KEY_DIR_MAP, KEY_MSG_DOWN, KEY_MSG_UP,
    KEY_STATIONS, SIGN_NEG_AT, SIGN_NEG_BITS_1F, SIGN_POS_AT, SIGN_POS_BITS_1F, SPEED_BASE,
    SPEED_BASE_BITS,
};
use war3::pe::PeImage;

const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const SUMMARY_REL: &str = "evidence/summaries/cam-edge-ev3-20261214.txt";
const SUMMARY_LF_SHA256: &str = "36595e0118ea11aabb5787725a021d54f75198b1d92ddc4160cdc2abe52ec743";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo_root 解析")
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn load_game_dll() -> Option<PeImage<'static>> {
    let path = repo_root().join("testdata/WarcraftIIIFrozenThrone/Game.dll");
    if !path.exists() {
        eprintln!("SKIP_ENV: corpus missing: {}", path.display());
        return None;
    }
    let data = std::fs::read(&path).expect("Game.dll 读取失败");
    assert_eq!(
        hex(&sha256(&data)),
        GAME_DLL_SHA256,
        "Game.dll sha256 身份门"
    );
    let leaked: &'static [u8] = Box::leak(data.into_boxed_slice());
    Some(PeImage::parse(leaked).expect("Game.dll PE 解析"))
}

fn va_bytes<'a>(image: &'a PeImage<'_>, va: u32, len: usize) -> &'a [u8] {
    let rva = image
        .va_to_rva(va)
        .unwrap_or_else(|| panic!("VA {va:#x} 转换 RVA 失败"));
    image
        .read(rva, len)
        .unwrap_or_else(|| panic!("VA {va:#x}+{len} 读取失败"))
}

fn va_dword(image: &PeImage<'_>, va: u32) -> u32 {
    u32::from_le_bytes(va_bytes(image, va, 4).try_into().unwrap())
}

fn cstr_at(image: &PeImage<'_>, va: u32, max: usize) -> String {
    let bytes = va_bytes(image, va, max);
    let end = bytes.iter().position(|&b| b == 0).expect("cstr 终止符");
    String::from_utf8(bytes[..end].to_vec()).expect("cstr UTF-8")
}

/// E8 rel32 调用目标解析（`site`＝指令起始 VA）。
fn e8_target(image: &PeImage<'_>, site: u32) -> u32 {
    let bytes = va_bytes(image, site, 5);
    assert_eq!(bytes[0], 0xe8, "站 {site:#x} 首字节须为 E8");
    let rel = i32::from_le_bytes(bytes[1..5].try_into().unwrap());
    (site as i64 + 5 + rel as i64) as u32
}

// ===== T1 摘要门＋207/207 计数行 =====

#[test]
fn t01_summary_sha256_gate() {
    let path = repo_root().join(SUMMARY_REL);
    let data = std::fs::read(&path).expect("cam-edge-ev3 摘要读取失败");
    assert_eq!(
        hex(&sha256(&data)),
        SUMMARY_LF_SHA256,
        "cam-edge-ev3 摘要 LF sha256 门（R346 双跑同哈希）"
    );
    let text = String::from_utf8_lossy(&data);
    assert!(
        text.contains("pass=207 fail=0"),
        "摘要合计行 pass=207 fail=0（R346 双跑同哈希）"
    );
}

// ===== T2 码表/跳表 PE 直读（R346①；摘要 S6） =====

#[test]
fn t02_code_table_and_jump_table_pins() {
    let Some(image) = load_game_dll() else { return };
    // 码表 11B @0x6f344328（索引=code−1；{1,2,4,5,6,8,9,10}→0／{3,7}→1／
    // code 11→139=0x8b 逸出）。
    let table = va_bytes(&image, drive_va::CODE_TABLE, 11);
    assert_eq!(table, CODE_TABLE_11B, "码表 11B PE 直读（摘要 S6 全读）");
    // 跳表 @0x6f344320 slot0/slot1 两值（8 项）。
    let slot0 = va_dword(&image, drive_va::JUMP_TABLE);
    let slot1 = va_dword(&image, drive_va::JUMP_TABLE + 4);
    assert_eq!(slot0, JUMP_SLOT_SCROLL, "跳表 slot0=滚动臂 0x6f343e54");
    assert_eq!(slot1, JUMP_SLOT_REJECT, "跳表 slot1=拒绝臂 0x6f343f66");
    assert_eq!(JUMP_TABLE_ITEMS, 8, "跳表 8 项（R346①）");
    assert_eq!(drive_va::FN_DISPATCHER, 0x6f34_3dd0);
    assert_eq!(drive_va::CAM_VT, 0x6f98_b37c);
    // vt 表基+0xc＝slot3 唯一数据引用（R339①）。
    assert_eq!(
        va_dword(&image, drive_va::CAM_VT + 0xc),
        drive_va::FN_DISPATCHER,
        "CCameraWar3 vt slot3=FUN_6f343dd0（vftable+0xc）"
    );
}

// ===== T3 dir→cursor_id 跳表与臂字节（R346⑤；摘要 S1） =====

#[test]
fn t03_cursor_jump_table_arm_bytes() {
    let Some(image) = load_game_dll() else { return };
    // 跳表 10 项 @0x6f34285c（dir−1 索引）→臂址逐项对拍。
    for (dir, cursor_id) in DIR_CURSOR_ID {
        let entry = va_dword(&image, drive_va::CURSOR_JT + (dir - 1) * 4);
        let arm = CURSOR_ARM_BYTES
            .iter()
            .find(|(va, _)| *va == entry)
            .unwrap_or_else(|| panic!("dir {dir} 臂址 {entry:#x} 须在臂字节表"));
        assert_eq!(arm.1[0], 0xbe, "臂 {entry:#x} 首字节 mov esi 立即");
        assert_eq!(
            u32::from_le_bytes(arm.1[1..5].try_into().unwrap()),
            cursor_id,
            "dir {dir} → cursor_id {cursor_id:#x}"
        );
        // 尾臂（cursor_id 0x11）直落 `8b cf`（mov edi,ecx）；余臂 `eb xx`
        // jmp 汇合点 0x6f342810。
        if cursor_id == 0x11 {
            assert_eq!(&arm.1[5..7], &[0x8b, 0xcf], "尾臂直落 8b cf");
        } else {
            assert_eq!(arm.1[5], 0xeb, "臂 {entry:#x} jmp rel8 至汇合点");
            let rel = i8::from_le_bytes([arm.1[6]]);
            let next = entry + 7;
            assert_eq!(
                (next as i64 + rel as i64) as u32,
                drive_va::CURSOR_JT_CONVERGE,
                "臂 {entry:#x} jmp 目标=汇合点 0x6f342810"
            );
        }
    }
    // dir 3/7 跳表项＝汇合点（无光标切换；R346⑤）。
    for dir in [3u32, 7] {
        let entry = va_dword(&image, drive_va::CURSOR_JT + (dir - 1) * 4);
        assert_eq!(
            entry,
            drive_va::CURSOR_JT_CONVERGE,
            "dir {dir} 跳表项=汇合点（无光标切换）"
        );
    }
    // 纯函数向量。
    assert_eq!(dir_cursor_id(1), Some(0xc));
    assert_eq!(dir_cursor_id(2), Some(0xd));
    assert_eq!(dir_cursor_id(4), Some(0xa));
    assert_eq!(dir_cursor_id(5), Some(0xe));
    assert_eq!(dir_cursor_id(6), Some(0x10));
    assert_eq!(dir_cursor_id(8), Some(0xb));
    assert_eq!(dir_cursor_id(9), Some(0xf));
    assert_eq!(dir_cursor_id(10), Some(0x11));
    for dir in [0u32, 3, 7, 11, 12] {
        assert_eq!(dir_cursor_id(dir), None, "dir {dir} 无光标切换");
    }
}

// ===== T4 双轴驱动常量与符号原语字节钉（R346⑥；摘要 S3） =====

#[test]
fn t04_axis_drive_constant_pins() {
    let Some(image) = load_game_dll() else { return };
    // 双速度基常量 PE 直读＝3000.0f（[0x6f951ea8]/[0x6f951eac]）。
    for va in [drive_va::SPEED_BASE_Y, drive_va::SPEED_BASE_X] {
        let bits = va_dword(&image, va);
        assert_eq!(
            f32::from_bits(bits),
            SPEED_BASE,
            "[{va:#x}]=3000.0f PE 直读"
        );
    }
    assert_eq!(SPEED_BASE_BITS, 3000.0f32.to_bits(), "3000.0f 位型常量");
    // FUN_6f3469c0 体内偏移 7/18 处 ±1.0f 字节钉。
    let body = va_bytes(&image, drive_va::FN_SIGN, 24);
    assert_eq!(
        u32::from_le_bytes(body[SIGN_NEG_AT..SIGN_NEG_AT + 4].try_into().unwrap()),
        SIGN_NEG_BITS_1F,
        "FUN_6f3469c0 @+7 = 0xbf800000（−1.0f）"
    );
    assert_eq!(
        u32::from_le_bytes(body[SIGN_POS_AT..SIGN_POS_AT + 4].try_into().unwrap()),
        SIGN_POS_BITS_1F,
        "FUN_6f3469c0 @+18 = 0x3f800000（+1.0f）"
    );
    assert_eq!(SIGN_NEG_BITS_1F, (-1.0f32).to_bits());
    assert_eq!(SIGN_POS_BITS_1F, 1.0f32.to_bits());
    // 槽基/对象偏移常量族。
    assert_eq!(drive_slot::Y_BASE, 0x45c);
    assert_eq!(drive_slot::X_BASE, 0x454);
    assert_eq!(drive_slot::MOUSE_SPEED, 0x4fc);
    assert_eq!(drive_slot::KEY_SPEED, 0x500);
    assert_eq!(drive_slot::MOUSESCROLLDISABLE, 0x30);
    assert_eq!(drive_slot::MODAL_FLAG, 0x2c);
    assert_eq!(drive_slot::HANDLE_GATE, 0x464);
    assert_eq!(gameui::IN_GAME_FLAG, 0x1ac);
    assert_eq!(gameui::SELECTION_OBJ, 0x24c);
    assert_eq!(gameui::SELECTION_BOX_OFF, 0xa0);
    assert_eq!(gameui::WF_SLOT, 0x3bc);
    assert_eq!(worldframe::SCROLL_FLAG, 0x1c0);
    assert_eq!(worldframe::DELAY_RING, 0x1b0);
}

// ===== T5 双轴 E8 四站直读＋vt[3] 直呼站字节（R346④⑥；摘要 S3/S9） =====

#[test]
fn t05_axis_e8_sites_and_vt3_call_bytes() {
    let Some(image) = load_game_dll() else { return };
    for site in drive_va::E8_Y_SITES {
        assert_eq!(
            e8_target(&image, site),
            drive_va::FN_Y_DRIVE,
            "E8 站 {site:#x} → FUN_6f347970"
        );
    }
    for site in drive_va::E8_X_SITES {
        assert_eq!(
            e8_target(&image, site),
            drive_va::FN_X_DRIVE,
            "E8 站 {site:#x} → FUN_6f343290"
        );
    }
    // vt[3] 直呼站三件字节 ff 52 0c（call dword ptr [edx+0xc]；R346 面①）。
    for site in drive_va::VT3_CALL_SITES {
        assert_eq!(
            va_bytes(&image, site, 3),
            &[0xff, 0x52, 0x0c],
            "vt[3] 直呼站 {site:#x} 字节 ff 52 0c"
        );
    }
}

// ===== T6 键盘臂四站锚窗机械对拍（R346③；摘要 S8） =====

/// 键盘臂锚窗机械形态（字节级；探针 S8 断言的 disasm 形态的字节对拍）：
/// 窗口 `[station, station+0x30)` 内须含 ①`movss xmm0,[esi+0x500]`
/// （`f3 0f 10 86 00 05 00 00`＝speed=[cam+0x500]）②`push {dir}`＝
/// `6a dir`（imm8）③E8 rel32→`FUN_6f342730`。站 VA＝臂内锚站非 push
/// 指令位（探针 `disasm_at(va,0x30)` 窗口约定）。
#[test]
fn t06_keyboard_arm_station_pins() {
    let Some(image) = load_game_dll() else { return };
    const MOVSS_ESI_500: [u8; 8] = [0xf3, 0x0f, 0x10, 0x86, 0x00, 0x05, 0x00, 0x00];
    for (key, station) in KEY_STATIONS {
        let win = va_bytes(&image, station, 0x30);
        let want = KEY_DIR_MAP
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, d)| *d)
            .unwrap();
        assert!(
            win.windows(8).any(|w| w == MOVSS_ESI_500),
            "键 {key:#x} 锚窗含 movss xmm0,[esi+0x500]"
        );
        assert!(
            win.windows(2).any(|w| w == [0x6a, want as u8]),
            "键 {key:#x} 锚窗含 push {want}"
        );
        // E8 rel32 目标对拍（窗口内起点 VA=station+偏移）。
        let mut e8_hit = false;
        for (i, w) in win.windows(5).enumerate() {
            if w[0] != 0xe8 {
                continue;
            }
            let site = station + i as u32;
            let rel = i32::from_le_bytes(w[1..5].try_into().unwrap());
            if (site as i64 + 5 + rel as i64) as u32 == drive_va::FN_APPLY_DIR {
                e8_hit = true;
                break;
            }
        }
        assert!(e8_hit, "键 {key:#x} 锚窗含 E8→FUN_6f342730");
    }
    // 纯函数向量＋判别结构常量。
    assert_eq!(keyboard_dir(0x204), Some(4));
    assert_eq!(keyboard_dir(0x205), Some(1));
    assert_eq!(keyboard_dir(0x206), Some(8));
    assert_eq!(keyboard_dir(0x207), Some(2));
    assert_eq!(keyboard_dir(0x203), None);
    assert_eq!(keyboard_dir(0x208), None);
    assert_eq!(KEY_MSG_DOWN, 0x4006_0064);
    assert_eq!(KEY_MSG_UP, 0x4006_0066);
}

// ===== T7 分派协议纯函数向量（R346①） =====

#[test]
fn t07_dispatch_outcome_vectors() {
    // 8 方向码→滚动臂。
    for code in DIRECTION_CODES {
        assert_eq!(
            dispatch_event(code, false),
            DispatchOutcome::ScrollArm,
            "code {code} → 滚动臂"
        );
    }
    // 码表值 1＝拒绝臂。
    assert_eq!(dispatch_event(3, false), DispatchOutcome::Reject);
    assert_eq!(dispatch_event(7, false), DispatchOutcome::Reject);
    // 越界码（dec edi; cmp edi,9; ja）＝拒绝臂：code 0／code>10。
    for code in [0u32, 12, 13, 0x20] {
        assert_eq!(
            dispatch_event(code, false),
            DispatchOutcome::Reject,
            "越界码 {code} → 拒绝臂"
        );
    }
    // code 11（edi=10）＝`cmp edi,9; ja` 范围检查挡入拒绝臂；码表
    // `idx10=0x8b` 逸出＝表值事实与控制流两面并录（控制流优先——模型
    // [`DispatchOutcome::Escape`] doc 注记；张力沿留归取证窗）。
    assert_eq!(dispatch_event(11, false), DispatchOutcome::Reject);
    assert_eq!(
        CODE_TABLE_11B[10], 139,
        "码表 idx10=0x8b 表值事实（逸出值 PE 钉）"
    );
    // code>=0x21＝其余 case 臂域（键盘/滚轮/旋转等）。
    assert_eq!(dispatch_event(0x21, false), DispatchOutcome::OtherCaseBand);
    assert_eq!(
        dispatch_event(KEY_MSG_DOWN, false),
        DispatchOutcome::OtherCaseBand
    );
    assert_eq!(
        dispatch_event(KEY_MSG_UP, false),
        DispatchOutcome::OtherCaseBand
    );
    // 模态门 [cam+0x2c]!=0 → return 0。
    assert_eq!(dispatch_event(1, true), DispatchOutcome::ModalGate);
}

// ===== T8 六门链真值表与滚动臂路由（R346②/R339②） =====

#[test]
fn t08_scroll_gates_and_route() {
    let pass = ScrollGates {
        handle_gate_zero: true,
        mousescroll_enabled: true,
        in_game: true,
        mode_gate_zero: true,
        not_box_select: true,
        not_dragging: true,
    };
    assert!(scroll_arm_gates_pass(&pass), "六门全过");
    // 每门单独翻转＝与门阻断。
    let flip = |mut g: ScrollGates, field: &str| {
        match field {
            "g1" => g.handle_gate_zero = false,
            "g2" => g.mousescroll_enabled = false,
            "g3" => g.in_game = false,
            "g4" => g.mode_gate_zero = false,
            "g5" => g.not_box_select = false,
            _ => g.not_dragging = false,
        }
        !scroll_arm_gates_pass(&g)
    };
    for field in ["g1", "g2", "g3", "g4", "g5", "g6"] {
        assert!(flip(pass, field), "{field} 翻转须阻断");
    }
    // 路由：active==0 停滚直落（不经门）；active!=0 六门裁决。
    assert_eq!(
        scroll_arm_route(false, &ScrollGates::default()),
        ScrollArmRoute::StopDirect,
        "active==0 直落停滚（R339②）"
    );
    assert_eq!(scroll_arm_route(true, &pass), ScrollArmRoute::Apply);
    assert_eq!(
        scroll_arm_route(true, &ScrollGates::default()),
        ScrollArmRoute::GateBlocked
    );
}

// ===== T9 施加体位分解（R339②/R346④；摘要 S2 业务名注记） =====

#[test]
fn t09_apply_direction_bit_split() {
    let sign_of = |domain: AxisDomain, axis: u32| -> f32 {
        match (domain, axis) {
            (AxisDomain::Y, 1) | (AxisDomain::X, 0) => 1.0,
            _ => -1.0,
        }
    };
    // dir=5＝bit0+bit2：axes[0]（Y up, axis=1）与 axes[2]（X left, axis=0）。
    let mut drive = AxisDrive::default();
    let mut cursor = ScrollCursorState::default();
    let out = apply_direction(5, true, 1.0, false, 0.0, sign_of, &mut drive, &mut cursor);
    assert!(out.axes[0].is_some(), "bit0→Y up 槽（axis=1）");
    assert!(out.axes[1].is_none(), "bit1 未置");
    assert!(out.axes[2].is_some(), "bit2→X left 槽（axis=0）");
    assert!(out.axes[3].is_none(), "bit3 未置");
    let a0 = out.axes[0].expect("axes[0]");
    assert_eq!(a0.slot_off, 0x45c + 4, "Y up 槽偏移 0x460");
    assert_eq!(a0.action, AxisAction::ApplyModifier);
    let a2 = out.axes[2].expect("axes[2]");
    assert_eq!(a2.slot_off, 0x454, "X left 槽偏移 0x454");
    // dir=10＝bit1+bit3：axes[1]（Y down, axis=0）与 axes[3]（X right, axis=1）。
    let mut drive = AxisDrive::default();
    let out = apply_direction(10, true, 1.0, false, 0.0, sign_of, &mut drive, &mut cursor);
    assert!(out.axes[1].is_some(), "bit1→Y down 槽（axis=0）");
    assert!(out.axes[3].is_some(), "bit3→X right 槽（axis=1）");
    assert_eq!(out.axes[1].expect("axes[1]").slot_off, 0x45c);
    assert_eq!(out.axes[3].expect("axes[3]").slot_off, 0x454 + 4);
    // dir=1＝仅 bit0；dir=8＝仅 bit3。
    let mut drive = AxisDrive::default();
    let out = apply_direction(1, true, 1.0, false, 0.0, sign_of, &mut drive, &mut cursor);
    assert!(out.axes[0].is_some() && out.axes[1..].iter().all(|a| a.is_none()));
    let out = apply_direction(8, true, 1.0, false, 0.0, sign_of, &mut drive, &mut cursor);
    assert!(out.axes[3].is_some() && out.axes[..3].iter().all(|a| a.is_none()));
    // 四正交码全集单臂命中一致性。
    for (dir, want_idx) in [(1u32, 0usize), (2, 1), (4, 2), (8, 3)] {
        let mut drive = AxisDrive::default();
        let out = apply_direction(dir, true, 1.0, false, 0.0, sign_of, &mut drive, &mut cursor);
        let hits: Vec<usize> = out
            .axes
            .iter()
            .enumerate()
            .filter(|(_, a)| a.is_some())
            .map(|(i, _)| i)
            .collect();
        assert_eq!(hits, vec![want_idx], "dir {dir} 单臂命中");
    }
}

// ===== T10 双轴驱动数学转录（R346⑥现文直代；数值语义沿留 ⑨b） =====

#[test]
fn t10_axis_drive_math_transcription() {
    let mut drive = AxisDrive::default();
    // Y 轴：v=sign×3000×speed；θ=axis；delta=sin(θ)·v。
    let step = drive.y_drive(1, true, 1.0, 0.5);
    assert_eq!(step.v, 1.0 * SPEED_BASE * 0.5);
    assert_eq!(step.theta, 1.0);
    assert_eq!(step.delta, 1.0f32.sin() * step.v);
    assert_eq!(step.action, AxisAction::ApplyModifier);
    assert_ne!(drive.y_handles[1], 0, "句柄写回槽");
    // X 轴：θ=axis−bias；delta=cos(θ)·v。
    let step = drive.x_drive(0, true, -1.0, 1.0, 0.25);
    assert_eq!(step.v, -1.0 * SPEED_BASE * 1.0);
    assert_eq!(step.theta, 0.0 - 0.25);
    assert_eq!(step.delta, (0.0f32 - 0.25).cos() * step.v);
    assert_ne!(drive.x_handles[0], 0);
    // active==0＝取消＋清槽（had_handle 承载注册表查有/查无）。
    let step = drive.y_drive(1, false, 1.0, 0.5);
    assert_eq!(step.action, AxisAction::CancelAndClear);
    assert!(step.had_handle, "步前槽非零＝真移除");
    assert_eq!(drive.y_handles[1], 0, "清槽");
    // 槽本就零的取消步＝注册表查无空转（清槽恒执行）。
    let step = drive.y_drive(1, false, 1.0, 0.5);
    assert_eq!(step.action, AxisAction::CancelAndClear);
    assert!(!step.had_handle);
}

// ===== T11 光标支站序承载（R339②/R346④；摘要 S2 尾段） =====

#[test]
fn t11_cursor_arm_outcome() {
    let mut drive = AxisDrive::default();
    let mut cursor = ScrollCursorState::default();
    let sign_of = |_: AxisDomain, _: u32| 1.0;
    // is_mouse==0＝光标支不承载（键盘臂）。
    let out = apply_direction(4, true, 1.0, false, 0.0, sign_of, &mut drive, &mut cursor);
    assert_eq!(out.cursor, CursorArmOutcome::NotMouse);
    assert!(!cursor.scroll_flag);
    assert_eq!(cursor.delay_depth, 0);
    // active!=0：dir 4→cursor_id 0xa；push＋设 id＋滚动态旗=1。
    let out = apply_direction(4, true, 1.0, true, 0.0, sign_of, &mut drive, &mut cursor);
    assert_eq!(
        out.cursor,
        CursorArmOutcome::ScrollCursor { cursor_id: 0xa },
        "dir 4 → cursor_id 0xa"
    );
    assert!(cursor.scroll_flag, "[wf+0x1c0]=1");
    assert_eq!(cursor.delay_depth, 1, "FUN_6f369810 push");
    assert_eq!(cursor.cursor_id, Some(0xa), "FUN_6f36d230 设 id");
    // active==0：旗清＋弹。
    let out = apply_direction(4, false, 1.0, true, 0.0, sign_of, &mut drive, &mut cursor);
    assert_eq!(out.cursor, CursorArmOutcome::StopCursor);
    assert!(!cursor.scroll_flag);
    assert_eq!(cursor.delay_depth, 0, "FUN_6f3697c0 弹");
    // 对角 dir 5→cursor_id 0xe。
    let out = apply_direction(5, true, 1.0, true, 0.0, sign_of, &mut drive, &mut cursor);
    assert_eq!(
        out.cursor,
        CursorArmOutcome::ScrollCursor { cursor_id: 0xe }
    );
    assert_eq!(cursor.cursor_id, Some(0xe));
}

// ===== T12 MovementModifier 面常量与 RTTI 走查（R346⑥；摘要 S4） =====

#[test]
fn t12_movement_modifier_rtti_chain() {
    let Some(image) = load_game_dll() else { return };
    // vtable 前 6 槽 PE 直读。
    for (i, want) in modifier::VT_SLOTS_6.iter().enumerate() {
        assert_eq!(
            va_dword(&image, modifier::VT_6F9529B8 + (i as u32) * 4),
            *want,
            "MovementModifier vt[{i}]"
        );
    }
    // RTTI 链机械走查：VT−4→COL→+0xc→TD→+8 cstr（e0341 T25 惯式；
    // COL/TD 读数=零桥直读钉）。
    let col = va_dword(&image, modifier::VT_6F9529B8 - 4);
    assert_ne!(col, 0, "VT−4→COL 非零");
    assert_eq!(
        col,
        modifier::RTTI_COL_6FA6C67C,
        "VT−4 读数=RTTI COL 0x6fa6c67c"
    );
    let td = va_dword(&image, col + 0xc);
    assert_ne!(td, 0, "COL+0xc→TD 非零");
    assert_eq!(td, modifier::RTTI_TD_6FB7AEB0, "COL+0xc→TD 0x6fb7aeb0");
    assert_eq!(cstr_at(&image, td + 8, 40), modifier::RTTI_NAME);
    // 工厂第二参=独立常量（非 VT−4 COL——R346⑥ `Ordinal_401(0x10,·,0xc7)`
    // 第二参 RTTI 语义名沿留）。
    assert_eq!(modifier::FACTORY_ARG2_6F9529D8, 0x6f95_29d8);
    assert_eq!(modifier::SIZE_0X10, 0x10);
    assert_eq!(modifier::FACTORY_TAG, 0xc7);
    assert_eq!(modifier::INIT_FIELD_4, 0);
    assert_eq!(modifier::INIT_FIELD_8, -1);
    assert_eq!(modifier::INIT_FIELD_C, -1);
    assert_eq!(modifier::APPLY_ARG5_DAT, 0x6fbb_81d4);
    assert_eq!(modifier::CANCEL_ARG2_DAT, modifier::APPLY_ARG5_DAT);
}
