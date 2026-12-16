//! E-0340 增补二十六/二十七/二十八（CAM-EDGE-EV R335／EV2B R336／EV2 R339）
//! 中键拖拽滚屏管理器 CDragScrollManager 全生命周期验收套件（DRAGSCROLL-W
//! 2026-12-16，对局台账 R410；消费窗零 REA job）。
//!
//! 权威面：`docs/evidence/e0340.md` 增补二十六 C①–C⑩／二十七 C⑪–C⑮／
//! 二十八 C⑯–C⑱／二十九 C⑲；验收向量＝在库 raw（`evidence/raw/
//! out-2026121408{5410,5825}-ev58-{b,c}-…`、`out-20261214090204-ev58-d-…`、
//! `out-20261212101949-cam-ev3-b1-umh3.json`，体级伪码/汇编/read_bytes 原样）
//! ＋Game.dll PE 直读站字节＋手算二元精确数值向量（2 的幂系数，f32 零舍入）。
//! 钉值机械引用／模型逐句转录；未逐体被调方=显式闭包承载；零 War3.exe 启动/
//! attach、零视觉判读、零取证探针。

#![allow(dead_code)]

mod common;

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use common::sha256;
use war3::camstate::{
    body_len as edge_body_len, drag_body_len, drag_trigger_gate, drag_va, field, forward_gate,
    lerp_f32, middle_button_stop_arm, ndc_normalize, slot10_cancel, slot3_dispatch,
    unproject_to_plane, vt_slot, CommitOutcome, DragScrollHost, DragScrollManager, FrustumCapture,
    ViewQuadBlock, ViewportRect, MIDDLE_BUTTON, SLOT7_RETURNS, SLOT9_STEPS,
};
use war3::game_input::{handler_stack as hs, modes as md};
use war3::pe::PeImage;

const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const RAW_B: &str = "evidence/raw/out-20261214085410-ev58-b-edge-bodies-v8ap.json";
const RAW_C: &str = "evidence/raw/out-20261214085825-ev58-c-edge-c-face-hosts-ty1l.json";
const RAW_D: &str = "evidence/raw/out-20261214090204-ev58-d-edge-tail-h2a3.json";
const RAW_CAM3: &str = "evidence/raw/out-20261212101949-cam-ev3-b1-umh3.json";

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

/// E8 rel32 调用目标解析（`site`＝指令起始 VA）。
fn e8_target(image: &PeImage<'_>, site: u32) -> u32 {
    let bytes = va_bytes(image, site, 5);
    assert_eq!(bytes[0], 0xe8, "站 {site:#x} 首字节须为 E8");
    let rel = i32::from_le_bytes(bytes[1..5].try_into().unwrap());
    (site as i64 + 5 + rel as i64) as u32
}

fn raw_text(rel: &str) -> String {
    std::fs::read_to_string(repo_root().join(rel))
        .unwrap_or_else(|e| panic!("raw {rel} 读取失败: {e}"))
}

/// raw 内 `entrypoint` 钉与相邻窗口内 `total_bytes` 钉共现（体长配对扫描；
/// raw 文件 content 为 JSON 双转义存储，针形=`\"entrypoint\":\"<va>\"`）。
fn raw_pair(entry_va: &str, total: usize) -> bool {
    for rel in [RAW_B, RAW_C, RAW_D, RAW_CAM3] {
        let data = raw_text(rel);
        let needle = format!("\\\"entrypoint\\\":\\\"{entry_va}\\\"");
        let Some(i) = data.find(&needle) else {
            continue;
        };
        let start = (i + needle.len()).min(data.len());
        let end = (start + 2400).min(data.len());
        if data[start..end].contains(&format!("\\\"total_bytes\\\":{total}")) {
            return true;
        }
    }
    false
}

// ===== T1 在库 raw 体级门（entrypoint+total_bytes 配对；体长钉） =====

#[test]
fn t01_raw_body_len_pins() {
    assert!(
        raw_pair("0x6f3739e0", drag_body_len::START),
        "FUN_6f3739e0 体长 217（ev58-c [07]）"
    );
    assert!(
        raw_pair("0x6f37a1d0", drag_body_len::MARK_ADVANCE),
        "FUN_6f37a1d0 体长 28（ev58-b [03]）"
    );
    assert!(
        raw_pair("0x6f373650", drag_body_len::STOP),
        "FUN_6f373650 体长 50（ev58-b [06]）"
    );
    assert!(
        raw_pair("0x6f37c520", drag_body_len::COMMIT),
        "FUN_6f37c520 体长 310（cam-ev3-b1 [05]）"
    );
    assert!(
        raw_pair("0x6f39fcd0", drag_body_len::SLOT3_DISPATCH),
        "FUN_6f39fcd0 体长 77（ev58-b [08]）"
    );
    assert!(
        raw_pair("0x6f3a4fa0", drag_body_len::C9_ARM),
        "FUN_6f3a4fa0 体长 62（ev58-b [10]）"
    );
    assert!(
        raw_pair("0x6f3a5da0", drag_body_len::RELEASE_ARM),
        "FUN_6f3a5da0 体长 78（ev58-b [12]）"
    );
    assert_eq!(
        drag_body_len::IS_DRAGGING,
        7,
        "FUN_6f374ae0 体长 7（ev2 S5 字节钉同长）"
    );
    assert_eq!(
        drag_body_len::UNPROJECT,
        549,
        "FUN_6f3747f0 体长 549（e0340 C④）"
    );
    // 既有 edge_pan::body_len 不受本刀波及（glob 共存自证）。
    assert_eq!(edge_body_len::ENABLE, 7, "edge_pan::body_len glob 共存");
}

// ===== T2 站字节 PE 直读（C2/C4/C6 站钉） =====

#[test]
fn t02_station_bytes_pe() {
    let Some(image) = load_game_dll() else { return };
    assert_eq!(
        va_bytes(&image, drag_va::FN_IS_DRAGGING, 7),
        &station_bytes_pin::IS_DRAGGING_7B[..],
        "FUN_6f374ae0 7B 全体（ev2 S5）"
    );
    assert_eq!(
        va_bytes(&image, drag_va::FN_MARK_ADVANCE, 28),
        &station_bytes_pin::MARK_ADVANCE_28B[..],
        "FUN_6f37a1d0 28B 全体（ev58-b [05] 汇编转录）"
    );
    assert_eq!(
        va_bytes(&image, drag_va::ST_FLAG_SET, 10),
        &station_bytes_pin::FLAG_SET_10B[..],
        "0x6f373aa2 置旗站（ev 摘要 S9）"
    );
    assert_eq!(
        va_bytes(&image, drag_va::ST_ADVANCE_READ, 7),
        &station_bytes_pin::ADVANCE_READ_7B[..],
        "0x6f37c539 +0x88 读站 disp32 形（C⑯勘正）"
    );
    assert_eq!(
        va_bytes(&image, drag_va::ST_ADVANCE_CLEAR, 10),
        &station_bytes_pin::ADVANCE_CLEAR_10B[..],
        "0x6f37c641 +0x88 清零站（C⑯）"
    );
}

/// 测试侧站字节钉（与模块 `station_bytes` 同源转录；独立副本防实现漂移）。
mod station_bytes_pin {
    pub const IS_DRAGGING_7B: [u8; 7] = [0x8b, 0x81, 0x84, 0x00, 0x00, 0x00, 0xc3];
    pub const MARK_ADVANCE_28B: [u8; 28] = [
        0x83, 0xb9, 0x84, 0x00, 0x00, 0x00, 0x00, 0x75, 0x03, 0x33, 0xc0, 0xc3, 0xc7, 0x81, 0x88,
        0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0xb8, 0x01, 0x00, 0x00, 0x00, 0xc3,
    ];
    pub const FLAG_SET_10B: [u8; 10] = [0xc7, 0x87, 0x84, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00];
    pub const ADVANCE_READ_7B: [u8; 7] = [0x83, 0xbf, 0x88, 0x00, 0x00, 0x00, 0x00];
    pub const ADVANCE_CLEAR_10B: [u8; 10] =
        [0xc7, 0x87, 0x88, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
    pub const VT_64B_HEX: &str = "b01f036f60cb346ff06a056fd0fc396fe062056f0063056fa00b356fe0c9396f0001356f80bb386f9008396fec68a86fb01f036f20cc346ff06a056f20093a6f";
}

// ===== T3 vt 0x6f98bee0 64B 三方交叉（raw JSON ↔ PE ↔ 模块钉） =====

#[test]
fn t03_vt_64b_three_way() {
    let pin_hex = station_bytes_pin::VT_64B_HEX;
    assert!(
        raw_text(RAW_C).contains(pin_hex),
        "ev58-c [36] read_bytes bytes_hex 在档（vt 64B）"
    );
    let module_hex = hex(&war3::camstate::station_bytes::VT_64B);
    assert_eq!(module_hex, pin_hex, "模块 vt 64B 钉与 raw 同源");
    let Some(image) = load_game_dll() else { return };
    let pe = va_bytes(&image, 0x6f98_bee0, 64);
    assert_eq!(hex(pe), pin_hex, "PE 直读 0x6f98bee0 64B 三方同值");
    // 11 槽＋slot12 分解（C⑧）。
    let slots: Vec<u32> = (0..13)
        .map(|i| u32::from_le_bytes(pe[i * 4..i * 4 + 4].try_into().unwrap()))
        .collect();
    assert_eq!(slots[0], vt_slot::SLOT0_ADDREF);
    assert_eq!(slots[1], vt_slot::SLOT1_DTOR);
    assert_eq!(slots[2], vt_slot::SLOT2);
    assert_eq!(slots[3], vt_slot::SLOT3_EVENT, "slot3=0x6f39fcd0 事件臂");
    assert_eq!(slots[4], vt_slot::SLOT4);
    assert_eq!(slots[5], vt_slot::SLOT5);
    assert_eq!(slots[6], vt_slot::SLOT6);
    assert_eq!(slots[7], vt_slot::SLOT7_STUB, "slot7 返 0 空桩");
    assert_eq!(slots[8], vt_slot::SLOT8);
    assert_eq!(slots[9], vt_slot::SLOT9_MINIMAP_FLAG, "slot9 小地图旗域");
    assert_eq!(slots[10], vt_slot::SLOT10_CANCEL, "slot10 取消槽");
    assert_eq!(
        slots[11],
        vt_slot::SLOT12_CSIGNAL_VT,
        "+0x2c=CSignalMode vt 基邻"
    );
}

// ===== T4 状态机向量 V1–V6（模型对拍 raw 伪码；含 C6 返值出入点） =====

#[derive(Default)]
struct Recorder {
    steps: RefCell<Vec<&'static str>>,
    project_in: RefCell<Vec<[f32; 3]>>,
    commit_in: RefCell<Vec<[f32; 3]>>,
}

const FIX_ROT: [f32; 3] = [40.0, 60.0, 20.0];

fn fixture_frustum() -> FrustumCapture {
    FrustumCapture {
        near: ViewQuadBlock {
            corners: [
                [0.0, 0.0, 10.0],
                [0.0, 4.0, 10.0],
                [8.0, 4.0, 10.0],
                [8.0, 0.0, 10.0],
            ],
        },
        far: ViewQuadBlock {
            corners: [
                [0.0, 0.0, 30.0],
                [0.0, 8.0, 30.0],
                [16.0, 8.0, 30.0],
                [16.0, 0.0, 30.0],
            ],
        },
    }
}

fn fixture_host<'a>(rec: &'a Recorder, top_slot: u32, mouse: (f32, f32)) -> DragScrollHost<'a> {
    DragScrollHost {
        top_slot,
        hide_ui_layers: Box::new(move |p| {
            assert_eq!(p, 4, "UI 层隐参数形=FUN_6f0b73b0(4)");
            rec.steps.borrow_mut().push("hide4");
        }),
        restore_ui_layers: Box::new(move |p| {
            assert_eq!(p, 4, "UI 层恢复参数形=FUN_6f0b74c0(4)");
            rec.steps.borrow_mut().push("restore4");
        }),
        prepare_projection: Box::new(move || rec.steps.borrow_mut().push("prepare")),
        capture_view_base: Box::new(move |f: &mut FrustumCapture| {
            rec.steps.borrow_mut().push("capture");
            *f = fixture_frustum();
        }),
        read_rotation: Box::new(move |r: &mut [f32; 3]| {
            rec.steps.borrow_mut().push("rot");
            *r = FIX_ROT;
        }),
        mouse_xy: mouse,
        viewport: ViewportRect {
            x0: 100.0,
            x1: 300.0,
            y0: 50.0,
            y1: 250.0,
        },
        project_terrain: Box::new(move |t: [f32; 3]| {
            rec.steps.borrow_mut().push("project");
            rec.project_in.borrow_mut().push(t);
            [t[0].min(100.0), t[1].min(100.0), t[2]]
        }),
        camera_commit: Box::new(move |c: [f32; 3]| {
            rec.steps.borrow_mut().push("cam_commit");
            rec.commit_in.borrow_mut().push(c);
        }),
    }
}

#[test]
fn t04_state_machine_vectors() {
    // V1 fresh：未拖拽全零路径（C3/C4/C5/C6 早退臂）。
    let rec = Recorder::default();
    let mut mgr = DragScrollManager::default();
    assert!(!mgr.is_dragging(), "V1 fresh 未拖拽");
    assert!(!mgr.mark_advance(), "V1 mark 未拖拽→0");
    assert_eq!(
        mgr.commit_frame(&mut fixture_host(&rec, 1, (0.0, 0.0))),
        CommitOutcome::NotDragging,
        "V1 commit 未拖拽→返 0"
    );
    assert!(
        !mgr.stop(&mut fixture_host(&rec, 1, (0.0, 0.0))),
        "V1 stop 未拖拽→0"
    );
    assert!(rec.steps.borrow().is_empty(), "V1 早退零闭包");

    // V2 启动：top 槽非空→隐层；捕获→旋转→反投影→置旗（C2 步序）。
    let rec = Recorder::default();
    let mut mgr = DragScrollManager::default();
    let r = mgr.start(&mut fixture_host(&rec, 1, (150.0, 150.0)), 15.0);
    assert!(!r.stopped_previous, "V2 首启无停旧");
    assert!(r.ui_hidden, "V2 top 槽非空→隐层");
    assert_eq!(
        r.captured_base,
        [2.5, 2.5, 15.0],
        "V2 捕获块基=手算反投影 (2.5,2.5,15)（远角 y=8 半程=4）"
    );
    assert_eq!(r.captured_rot, FIX_ROT, "V2 旋转向量捕获");
    assert_eq!(r.z_plane, 15.0);
    assert!(mgr.is_dragging(), "V2 置旗后进行中");
    assert_eq!(
        &*rec.steps.borrow(),
        &["hide4", "prepare", "capture", "rot"],
        "V2 步序=隐层→预备→捕获→旋转（反投影为纯函数无闭包）"
    );

    // V3 停用：top 槽非空→恢复层→清旗→true；二次停用→false（C5）。
    assert!(
        mgr.stop(&mut fixture_host(&rec, 1, (0.0, 0.0))),
        "V3 停用→1"
    );
    assert!(!mgr.is_dragging(), "V3 清旗");
    assert_eq!(rec.steps.borrow().last(), Some(&"restore4"), "V3 恢复层");
    assert!(
        !mgr.stop(&mut fixture_host(&rec, 1, (0.0, 0.0))),
        "V3 二次停用→0"
    );

    // V4 重启：已在拖拽→先停（恢复层）再启（C2 首分支）。
    let rec = Recorder::default();
    let mut mgr = DragScrollManager::default();
    mgr.start(&mut fixture_host(&rec, 0, (150.0, 150.0)), 15.0);
    let r2 = mgr.start(&mut fixture_host(&rec, 0, (150.0, 150.0)), 15.0);
    assert!(r2.stopped_previous, "V4 重启先停");
    assert!(!r2.ui_hidden, "V4 top 槽空→不隐层");
    assert!(!rec.steps.borrow().contains(&"hide4"), "V4 top 槽空零隐层");

    // V5 提交：置标→反投影新世界点→目标→投影→相机提交→回写→清标（C6）。
    let rec = Recorder::default();
    let mut mgr = DragScrollManager::default();
    mgr.start(&mut fixture_host(&rec, 0, (150.0, 150.0)), 15.0);
    // 标记 0→零写入返 1（C⑥勘正点：任务书「返 0」以 raw 为准）。
    assert_eq!(
        mgr.commit_frame(&mut fixture_host(&rec, 0, (250.0, 150.0))),
        CommitOutcome::IdleFlagUntouched,
        "V5 flag==0 零写入返 1"
    );
    assert!(mgr.mark_advance(), "V5 置标→1");
    let out = mgr.commit_frame(&mut fixture_host(&rec, 0, (250.0, 150.0)));
    let CommitOutcome::Committed(c) = out else {
        panic!("V5 应提交");
    };
    assert_eq!(
        c.new_world,
        [7.5, 2.5, 15.0],
        "V5 新世界点手算 (7.5,2.5,15)（t=0.25 与 u 无关）"
    );
    assert_eq!(
        c.raw_target,
        [35.0, 60.0, 20.0],
        "V5 目标=rot−(new−base) 手算"
    );
    assert_eq!(c.projected, [35.0, 60.0, 20.0], "V5 投影替身 min 钳");
    assert_eq!(mgr.captured_base, c.new_world, "V5 base←新世界点");
    assert_eq!(mgr.captured_rot, c.projected, "V5 rot←投影后目标");
    assert!(!mgr.advance, "V5 清标记");
    assert_eq!(
        rec.commit_in.borrow().last(),
        Some(&[35.0, 60.0, 20.0]),
        "V5 相机提交入参=投影后目标"
    );
    assert_eq!(rec.project_in.borrow().len(), 1, "V5 边界投影恰一次");
    // 提交后标记已清→再提交=零写入。
    assert_eq!(
        mgr.commit_frame(&mut fixture_host(&rec, 0, (250.0, 150.0))),
        CommitOutcome::IdleFlagUntouched,
        "V5 提交后再提交=零写入"
    );
    assert_eq!(rec.project_in.borrow().len(), 1, "V5 零写入不触发投影");

    // V6 推进置标未拖拽路径已由 V1 覆盖；标记置位后停用→提交走未拖拽返 0。
    let rec = Recorder::default();
    let mut mgr = DragScrollManager::default();
    mgr.start(&mut fixture_host(&rec, 0, (150.0, 150.0)), 15.0);
    assert!(mgr.mark_advance(), "V6 置标");
    assert!(mgr.stop(&mut fixture_host(&rec, 0, (0.0, 0.0))), "V6 停用");
    assert_eq!(
        mgr.commit_frame(&mut fixture_host(&rec, 0, (250.0, 150.0))),
        CommitOutcome::NotDragging,
        "V6 停用后提交→返 0（旗残留不复活）"
    );
}

// ===== T5 反投影核数值向量（手算二元精确值） =====

#[test]
fn t05_unproject_numeric_vectors() {
    let near = ViewQuadBlock {
        corners: [
            [0.0, 0.0, 10.0],
            [0.0, 4.0, 10.0],
            [8.0, 4.0, 10.0],
            [8.0, 0.0, 10.0],
        ],
    };
    let far = ViewQuadBlock {
        corners: [
            [0.0, 0.0, 30.0],
            [0.0, 8.0, 30.0],
            [16.0, 8.0, 30.0],
            [16.0, 0.0, 30.0],
        ],
    };
    // 角点恒等：(0,0)→c0、(1,1)→c2（t=0/1 两端）。
    assert_eq!(
        unproject_to_plane(&near, &far, 0.0, 0.0, 10.0),
        [0.0, 0.0, 10.0],
        "角点 (0,0) z=c0.z→出 c0"
    );
    assert_eq!(
        unproject_to_plane(&near, &far, 1.0, 1.0, 30.0),
        [16.0, 8.0, 30.0],
        "角点 (1,1) z=f2.z→出 f2"
    );
    // dyadic 中点：u=.25 v=.5 z=15 → (2.5,2.5,15)（近 y=2、远 y=4、t=.25）。
    assert_eq!(
        unproject_to_plane(&near, &far, 0.25, 0.5, 15.0),
        [2.5, 2.5, 15.0],
        "中点向量手算 t=0.25"
    );
    // 角序甄别块（z 角 {10,12,20,16}；错序会得 19/17 镜像值）。
    let order = ViewQuadBlock {
        corners: [
            [0.0, 0.0, 10.0],
            [0.0, 0.0, 12.0],
            [0.0, 0.0, 20.0],
            [0.0, 0.0, 16.0],
        ],
    };
    assert_eq!(
        order.point(0.0, 0.25)[2],
        lerp_f32(10.0, 12.0, 0.25),
        "u=0 侧角序=c0→c1 按 v"
    );
    assert_eq!(order.point(0.0, 0.25)[2], 10.5);
    assert_eq!(
        order.point(1.0, 0.25)[2],
        17.0,
        "u=1 侧角序=c3→c2 按 v（16+(20−16)*.25）"
    );
    assert_eq!(order.point(1.0, 0.75)[2], 19.0, "u=1 侧 v=.75→19");
    // lerp 形=a+(b−a)·t（引擎两文字序同型）。
    assert_eq!(lerp_f32(2.0, 4.0, 0.25), 2.5);
}

// ===== T6 NDC 归一向量（FUN_6f36c900；C8 勘误候选①注记） =====

#[test]
fn t06_ndc_normalize_vector() {
    let rect = ViewportRect {
        x0: 100.0,
        x1: 300.0,
        y0: 50.0,
        y1: 250.0,
    };
    let (u, v) = ndc_normalize(&rect, 150.0, 150.0);
    assert_eq!(u, 0.25, "u=(mx−x0)/(x1−x0)");
    assert_eq!(
        v, 0.5,
        "v=(my−y0)/(y1−y0)；y0=[h+0x12c]（C④ 文面分子笔误勘误候选①）"
    );
    let (u2, v2) = ndc_normalize(&rect, 300.0, 250.0);
    assert_eq!((u2, v2), (1.0, 1.0), "右上角=1,1");
}

// ===== T7 slot3 四臂 join 分派（单源=game_input::modes） =====

#[test]
fn t07_slot3_dispatch_join() {
    assert_eq!(
        slot3_dispatch(0x1a_0068),
        Some(0x6f3a_6a00),
        "0x1a0068→6f3a6a00（C⑥）"
    );
    assert_eq!(
        slot3_dispatch(0x1a_0064),
        Some(0x6f3a_5da0),
        "0x1a0064→6f3a5da0"
    );
    assert_eq!(
        slot3_dispatch(0x1a_0065),
        Some(0x6f3a_0f50),
        "0x1a0065→6f3a0f50"
    );
    assert_eq!(
        slot3_dispatch(0x4005_00c9),
        Some(0x6f3a_4fa0),
        "c9→6f3a4fa0 中键停用臂"
    );
    assert_eq!(slot3_dispatch(0x1a_0069), None, "他码返 0 形");
    assert_eq!(slot3_dispatch(0), None);
    // 单源 join：臂集与 modes 表零漂移（不复制表）。
    assert_eq!(md::DRAG_SCROLL_ARMS.len(), 4);
    for (code, body) in md::DRAG_SCROLL_ARMS {
        assert_eq!(
            slot3_dispatch(code),
            Some(body),
            "join 臂 {code:#x}→{body:#x}"
        );
    }
    assert_eq!(
        hs::DRAGSCROLL_MGR_FIELD,
        field::CGAMEUI_FIELD,
        "0x250 槽 join"
    );
}

// ===== T8 中键停用臂模型（FUN_6f3a4fa0；C⑩） =====

#[test]
fn t08_middle_stop_arm() {
    let rec = Recorder::default();
    let mut mgr = DragScrollManager::default();
    mgr.start(&mut fixture_host(&rec, 0, (150.0, 150.0)), 15.0);
    let r = middle_button_stop_arm(
        &mut mgr,
        &mut fixture_host(&rec, 1, (0.0, 0.0)),
        MIDDLE_BUTTON,
    );
    assert!(r.button_hit, "[e+0x14]==2 命中");
    assert!(r.stopped, "停用→1");
    assert!(r.mode_restore, "停用非零→模态恢复链");
    assert!(!mgr.is_dragging(), "停用后旗清");
    assert_eq!(rec.steps.borrow().last(), Some(&"restore4"), "恢复层");
    // 他键→返 0 形。
    let rec = Recorder::default();
    let mut mgr = DragScrollManager::default();
    mgr.start(&mut fixture_host(&rec, 0, (150.0, 150.0)), 15.0);
    let r3 = middle_button_stop_arm(&mut mgr, &mut fixture_host(&rec, 1, (0.0, 0.0)), 3);
    assert!(
        !r3.button_hit && !r3.stopped && !r3.mode_restore,
        "他键返 0 形"
    );
    assert!(mgr.is_dragging(), "他键零副作用");
    // 命中但无拖拽→停用 0、不走恢复（引擎返 1 形仍成立）。
    let rec = Recorder::default();
    let mut mgr = DragScrollManager::default();
    let r0 = middle_button_stop_arm(
        &mut mgr,
        &mut fixture_host(&rec, 1, (0.0, 0.0)),
        MIDDLE_BUTTON,
    );
    assert!(r0.button_hit, "命中");
    assert!(!r0.stopped && !r0.mode_restore, "无拖拽停用 0→不恢复");
}

// ===== T9 转发门/拖拽启动门（C⑲ 三容器共享核 + 0x1a0068 ==2 支） =====

#[test]
fn t09_gates() {
    assert!(forward_gate(1), "[e+0x28]==1 转发门");
    assert!(forward_gate(4), "[e+0x28]==4 转发门");
    assert!(!forward_gate(2), "2 不走转发（走启动）");
    assert!(!forward_gate(0));
    assert!(drag_trigger_gate(2), "==2 拖拽启动支");
    assert!(!drag_trigger_gate(1) && !drag_trigger_gate(4));
    assert_eq!(MIDDLE_BUTTON, 2, "中键位");
}

// ===== T10 slot10 取消槽/slot9 步序/slot7 空桩（C⑧） =====

#[test]
fn t10_slot_models() {
    let rec = Recorder::default();
    let mut mgr = DragScrollManager::default();
    mgr.start(&mut fixture_host(&rec, 0, (150.0, 150.0)), 15.0);
    let r = slot10_cancel(&mut mgr, &mut fixture_host(&rec, 1, (0.0, 0.0)));
    assert!(
        r.wf_f1c0_cleared && r.wf_f1c4_set,
        "wf 旗面恒写（伪码形状承载）"
    );
    assert!(r.stopped, "FUN_6f391fa0→FUN_6f373650 停拖拽");
    assert!(r.backup_duration_reset, "尾站 FUN_6f27cb00 备用时长复位");
    assert!(!mgr.is_dragging());
    assert_eq!(rec.steps.borrow().last(), Some(&"restore4"), "停用内恢复层");
    assert_eq!(SLOT9_STEPS.len(), 6, "slot9 步序六段（ev58-d [06] 逐句）");
    assert!(
        SLOT9_STEPS[0].contains("6f34f3a0"),
        "slot9 步序首段=CGameUI getter"
    );
    assert!(SLOT9_STEPS[3].contains("0x1c0"), "slot9 旗域段");
    assert_eq!(SLOT7_RETURNS, 0, "slot7 返 0 空桩");
}

// ===== T11 布局偏移钉（C②+C④；0x8c 组成） =====

#[test]
fn t11_layout_offsets() {
    assert_eq!(field::VIEW_BASE_BLOCK, 0x0c, "+0xc 捕获视基块");
    assert_eq!(field::FAR_BLOCK, 0x3c, "+0x3c 远块");
    assert_eq!(field::CAPTURED_ROT, 0x6c, "+0x6c 捕获旋转向量");
    assert_eq!(field::CAPTURED_BASE, 0x78, "+0x78 捕获块基");
    assert_eq!(field::DRAGGING, 0x84, "+0x84 拖拽进行旗");
    assert_eq!(field::ADVANCE, 0x88, "+0x88 推进标记");
    assert_eq!(field::MGR_ALLOC_BYTES, 0x8c, "Ordinal_401(0x8c,...)（C⑱）");
    assert_eq!(field::CGAMEUI_FIELD, 0x250, "[CGameUI] 管理器槽（C⑱）");
    // 布局闭合：0xc + 0x60（两块）+ 0xc + 0xc + 0x4 + 0x4 = 0x8c。
    assert_eq!(
        field::VIEW_BASE_BLOCK + 0x60 + 0xc + 0xc + 4 + 4,
        field::MGR_ALLOC_BYTES
    );
    assert_eq!(
        field::FAR_BLOCK - field::VIEW_BASE_BLOCK,
        0x30,
        "近块 4×vec3=48B"
    );
    assert_eq!(
        field::CAPTURED_ROT - field::FAR_BLOCK,
        0x30,
        "远块 4×vec3=48B"
    );
}

// ===== T12 caller census E8 解析（S8/S9/C⑪/C⑯/S12） =====

#[test]
fn t12_caller_census_e8() {
    let Some(image) = load_game_dll() else { return };
    for site in drag_va::START_CALLERS {
        assert_eq!(
            e8_target(&image, site),
            drag_va::FN_START,
            "启动体 caller {site:#x}→FUN_6f3739e0（恰 4）"
        );
    }
    for site in drag_va::STOP_CALLERS {
        assert_eq!(
            e8_target(&image, site),
            drag_va::FN_STOP,
            "停用体 caller {site:#x}→FUN_6f373650（恰 6）"
        );
    }
    assert_eq!(
        e8_target(&image, drag_va::MARK_CALLER),
        drag_va::FN_MARK_ADVANCE,
        "置标唯一 caller 0x6f3681a1（slot16）"
    );
    assert_eq!(
        e8_target(&image, drag_va::COMMIT_CALLER),
        drag_va::FN_COMMIT,
        "提交唯一 caller 0x6f368597（wf slot11）"
    );
    for site in drag_va::PREDICATE_CALLERS {
        assert_eq!(
            e8_target(&image, site),
            drag_va::FN_IS_DRAGGING,
            "谓词 caller {site:#x}→FUN_6f374ae0（恰 5）"
        );
    }
    assert_eq!(
        e8_target(&image, 0x6f34_af1b),
        drag_va::FN_CTOR,
        "ctor 唯一 caller 0x6f34af1b=CGameUI ctor（ev2 S12）"
    );
}
