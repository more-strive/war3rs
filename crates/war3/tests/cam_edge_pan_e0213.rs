//! E-0213 增补（CAM-EDGE-EV·battle 台账 R335）边缘滚动施加级与光标屏幕 xy 源链
//! 验收套件（CAM-EDGE-W R341，2026-12-14；R338/R340 班中被 WSIM-W31/HUD-PRESENT-W
//! 先落库占号＝两度让号实取 R341）。
//!
//! 权威面：`docs/evidence/e0213.md` 增补（CAM-EDGE-EV R335）②③④⑤⑥⑧⑨⑩⑪节；
//! 班中 R336/R339（CAM-EDGE-EV2B/EV2）勘正三件以语义标签随注（机械站面不回填）；
//! 验收向量：`evidence/summaries/cam-edge-ev-20261214.txt`（sha256
//! `79ba26ee…763a5`，31/31 PASS 双跑同哈希）；模型来源：
//! `evidence/parsers/probe_cam_edge_ev_static.py` v2（sha256 `5ef807dc…99da0`）。
//! 钉值机械引用／模型逐句转录；消费窗零 REA job、零 War3.exe 启动/attach、
//! 零视觉判读。

#![allow(dead_code)]

mod common;

use std::path::{Path, PathBuf};

use common::sha256;
use war3::camstate::{
    band, body_len, cam_mgr, pan_apply_tween, speed_pref, tick_gate, va as pan_va, ApplyGates,
    ApplyRoute, PanBand, SecondReadouts, ACC_CAP, ACC_CAP_BITS, BACKUP_BODY_11B, CHAIN_FLAGS,
    ENABLE_ARM_7B, ENABLE_BODY_7B, PAN_PERIOD, PAN_PERIOD_BITS, PRODUCER_EXCLUSIONS,
};
use war3::game_input::{
    cursor_cache, cursor_va, message_route, CursorFeed, MessageRoute, BUTTON_FAMILY,
    CACHE_WRITE_CALLERS, CAMERA_DOMAIN_ZERO_READERS, GETCURSORPOS_STATIONS,
    MOUSE_CACHE_READER_FAMILIES, SETCURSORPOS_STATIONS, WM_CAPTURECHANGED, WM_MOUSEMOVE,
    WM_MOUSEWHEEL, WNDPROC_FEED_STATIONS,
};
use war3::pe::PeImage;

const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const SUMMARY_REL: &str = "evidence/summaries/cam-edge-ev-20261214.txt";
const SUMMARY_LF_SHA256: &str = "79ba26eebae64762bc4ed6e64426a1ef1bb8ce74089e4cf529c88985703763a5";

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

/// `.text` 节（base_va, slice），与探针 `min(raw_size, virtual_size)` 同界。
fn text_slice<'a>(image: &'a PeImage<'_>) -> (u32, &'a [u8]) {
    let sec = image.section(".text").expect(".text 节");
    let rva = sec.virtual_address;
    let len = sec.raw_size.min(sec.virtual_size) as usize;
    let base = image.image_base() + rva;
    (base, image.read(rva, len).expect(".text 读取"))
}

fn va_bytes<'a>(image: &'a PeImage<'_>, va: u32, len: usize) -> &'a [u8] {
    let rva = image
        .va_to_rva(va)
        .unwrap_or_else(|| panic!("VA {va:#x} 转换 RVA 失败"));
    image
        .read(rva, len)
        .unwrap_or_else(|| panic!("VA {va:#x}+{len} 读取失败"))
}

/// 全 `.text` 扫 E8 rel32 直调某目标的调用指令起始 VA 列表。
fn scan_e8_callers(image: &PeImage<'_>, target_va: u32) -> Vec<u32> {
    let (base, text) = text_slice(image);
    let mut out = Vec::new();
    for i in 0..text.len().saturating_sub(5) {
        if text[i] == 0xe8 {
            let rel = i32::from_le_bytes(text[i + 1..i + 5].try_into().unwrap());
            let site = base + i as u32;
            if (site as i64 + 5 + rel as i64) as u32 == target_va {
                out.push(site);
            }
        }
    }
    out
}

/// 窗口 `[start_va, start_va + len)` 内所有 E8 rel32 调用 `(site_va, target_va)`。
fn e8_calls_in_window(image: &PeImage<'_>, start_va: u32, len: usize) -> Vec<(u32, u32)> {
    let bytes = va_bytes(image, start_va, len);
    let mut out = Vec::new();
    for i in 0..bytes.len().saturating_sub(4) {
        if bytes[i] == 0xe8 {
            let rel = i32::from_le_bytes(bytes[i + 1..i + 5].try_into().unwrap());
            let site = start_va + i as u32;
            let target = (site as i64 + 5 + rel as i64) as u32;
            out.push((site, target));
        }
    }
    out
}

/// 全 `.text` 扫 LE dword，返回 `(va, prev1, prev2)`（va=dword 操作数起始位）。
fn scan_text_dword(image: &PeImage<'_>, val: u32) -> Vec<(u32, u8, u8)> {
    let (base, text) = text_slice(image);
    let pat = val.to_le_bytes();
    let mut out = Vec::new();
    for i in 0..=text.len().saturating_sub(4) {
        if text[i..i + 4] == pat {
            let p1 = if i >= 1 { text[i - 1] } else { 0 };
            let p2 = if i >= 2 { text[i - 2] } else { 0 };
            out.push((base + i as u32, p1, p2));
        }
    }
    out
}

/// `ff 15 / ff 25 <slot_va>` 间接调用/跳转站（返回 abs 操作数位）。
fn scan_ff15(image: &PeImage<'_>, slot_va: u32) -> Vec<u32> {
    scan_text_dword(image, slot_va)
        .into_iter()
        .filter(|&(_, p1, p2)| p2 == 0xff && (p1 == 0x15 || p1 == 0x25))
        .map(|(va, _, _)| va)
        .collect()
}

// ===== 节 0：摘要 sha256 钉与关键行复读 =====

#[test]
fn summary_digest_and_counts_pinned() {
    let raw = std::fs::read(repo_root().join(SUMMARY_REL)).expect("摘要文件读取");
    let lf = String::from_utf8(raw)
        .expect("摘要 UTF-8")
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    assert_eq!(
        hex(&sha256(lf.as_bytes())),
        SUMMARY_LF_SHA256,
        "cam-edge-ev-20261214.txt LF 归一 sha256 钉"
    );
    assert!(
        lf.contains("== 合计: pass=31 fail=0 =="),
        "探针自检 31/31 全绿计数行"
    );
    assert!(
        lf.contains("S8 FUN_6f27cca0 唯一 caller=0x6f1c1f0f"),
        "S8 使能唯一 caller 锚行"
    );
    assert!(
        lf.contains("S8 FUN_6f27cc30 唯一 caller=0x6f1c1cba"),
        "S8 拆解唯一 caller 锚行"
    );
    assert!(
        lf.contains("S5 DAT_6fbb82c4 push 站集=WRES-EV §2 四站钉+1"),
        "S5 周期常量四 push 站钉行"
    );
}

// ===== 节 1：四原语字节形＋tick 门使能臂＋钳上限 PE 常量钉（增补⑤） =====

#[test]
fn primitives_and_cap_bytes_pinned_in_game_dll() {
    let Some(image) = load_game_dll() else {
        return;
    };
    assert_eq!(
        va_bytes(&image, pan_va::FN_ENABLE, body_len::ENABLE),
        &ENABLE_BODY_7B,
        "FUN_6f27cca0 7B 使能微写体 @0x6f27cca0"
    );
    assert_eq!(
        va_bytes(&image, pan_va::FN_BACKUP, body_len::BACKUP),
        &BACKUP_BODY_11B,
        "FUN_6f27cb00 11B 备用时长原语 @0x6f27cb00"
    );
    // e0250 增补九③：tick 门使能臂指令起 0x6f27dc10（操作数位 0x6f27dc12）`cmp dword ptr [0x6fbe4fd0], 0`
    assert_eq!(
        va_bytes(&image, pan_va::TICK_GATE_ARM, ENABLE_ARM_7B.len()),
        &ENABLE_ARM_7B,
        "tick 门使能臂 CMP [0x6fbe4fd0],0 @0x6f27dc10"
    );
    // e0250:1644 / e0254 事实⑥：常量池 DAT_6fb593ec = 0.5f (0x3F000000)
    assert_eq!(
        va_bytes(&image, band::CLAMP_CAP_6FB593EC, 4),
        &ACC_CAP_BITS.to_le_bytes(),
        "DAT_6fb593ec=0.5f 位形 0x3f000000 PE 直读钉"
    );
    assert_eq!(ACC_CAP.to_bits(), ACC_CAP_BITS);
    assert_eq!(PAN_PERIOD.to_bits(), PAN_PERIOD_BITS);
}

// ===== 节 2：四原语与平移核 caller census＋施加级体内调用锚（增补③④⑤） =====

#[test]
fn caller_census_and_apply_chain_e8_anchors() {
    let Some(image) = load_game_dll() else {
        return;
    };
    // 四原语 E8 caller census（S8 表）
    assert_eq!(
        scan_e8_callers(&image, pan_va::FN_ENABLE),
        pan_va::ENABLE_CALLERS,
        "FUN_6f27cca0 E8 恰 1 站"
    );
    assert_eq!(
        scan_e8_callers(&image, pan_va::FN_BACKUP),
        pan_va::BACKUP_CALLERS,
        "FUN_6f27cb00 E8 恰 2 站"
    );
    assert_eq!(
        scan_e8_callers(&image, pan_va::FN_TEARDOWN),
        pan_va::TEARDOWN_CALLERS,
        "FUN_6f27cc30 E8 恰 1 站"
    );
    assert_eq!(
        scan_e8_callers(&image, pan_va::FN_RESET),
        pan_va::RESET_CALLERS,
        "FUN_6f27cf10 E8 恰 1 站"
    );
    // 增补④ 负结论：两平移核 caller 全谱封闭（静态零边缘滚动宿主）
    assert_eq!(
        scan_e8_callers(&image, cam_mgr::FN_PAN_INSTANT),
        vec![0x6f1f_198c, 0x6f1f_1aa3, 0x6f20_9fc8],
        "FUN_6f344420 E8 恰 3 站（增补④）"
    );
    assert_eq!(
        scan_e8_callers(&image, cam_mgr::FN_PAN_TIMED),
        vec![0x6f1f_19eb, 0x6f1f_1a50, 0x6f20_a062, 0x6f27_d54d],
        "FUN_6f344750 E8 恰 4 站（增补④）"
    );
    // FUN_6f26b620 主区间内 E8 含行走链泵与在局门
    let gate_calls = e8_calls_in_window(&image, pan_va::FN_TICK_GATE, body_len::TICK_GATE);
    assert!(
        gate_calls.iter().any(|&(_, t)| t == pan_va::FN_WALK_PUMP),
        "FUN_6f26b620 主区间必调 FUN_6f030850 行走链泵"
    );
    assert!(
        gate_calls
            .iter()
            .any(|&(_, t)| t == pan_va::FN_IN_GAME_GATE),
        "FUN_6f26b620 主区间必调 FUN_6f30e9a0 在局门"
    );
    // FUN_6f27d450 278B 体内核心调用链：软加 @0x6f27d463、mgr getter、目标缓存、0.5f tween @0x6f27d54d
    let apply_calls = e8_calls_in_window(&image, pan_va::FN_APPLY, body_len::APPLY);
    assert!(
        apply_calls.contains(&(0x6f27_d463, pan_va::FN_SOFT_ADD)),
        "FUN_6f27d450 软加站 0x6f27d463→FUN_6f0529d0"
    );
    assert!(
        apply_calls
            .iter()
            .any(|&(_, t)| t == cam_mgr::FN_MGR_GETTER),
        "FUN_6f27d450 调 FUN_6f34da20 相机管理器 getter"
    );
    assert!(
        apply_calls.iter().any(|&(_, t)| t == 0x6f66_6d50),
        "FUN_6f27d450 调 FUN_6f666d50 目标缓存读"
    );
    assert!(
        apply_calls.contains(&(0x6f27_d54d, cam_mgr::FN_PAN_TIMED)),
        "FUN_6f27d450 0.5f tween 重施加站 0x6f27d54d→FUN_6f344750"
    );
}

// ===== 节 3：对象带 S5／速度因子 S9／光标源链 S1·S8 站面 PE 对拍 =====

#[test]
fn band_speed_and_cursor_stations_pinned_in_game_dll() {
    let Some(image) = load_game_dll() else {
        return;
    };
    // S5 平移带关键站面计数与确址
    assert_eq!(
        scan_text_dword(&image, band::DAT_ACC1_6FBE4FC4).len(),
        8,
        "S5 DAT_6fbe4fc4 .text 站恰 8"
    );
    let fd0_vas: Vec<u32> = scan_text_dword(&image, band::DAT_ENABLE_6FBE4FD0)
        .into_iter()
        .map(|(va, _, _)| va)
        .collect();
    assert_eq!(
        fd0_vas,
        vec![0x6f27_cc78, 0x6f27_cca2, 0x6f27_dc12],
        "S5 DAT_6fbe4fd0 .text 站恰 3"
    );
    assert_eq!(
        scan_text_dword(&image, band::DAT_BACKUP_6FBB81CC).len(),
        7,
        "S5 DAT_6fbb81cc .text 站恰 7"
    );
    let period_all = scan_text_dword(&image, band::DAT_PERIOD_6FBB82C4);
    assert_eq!(period_all.len(), 5, "S5 DAT_6fbb82c4 .text 站恰 5");
    let period_push: Vec<u32> = period_all
        .into_iter()
        .filter(|&(_, p1, _)| p1 == 0x68)
        .map(|(va, _, _)| va)
        .collect();
    assert_eq!(
        period_push,
        vec![0x6f26_de74, 0x6f27_d45f, 0x6f27_d709, 0x6f76_ebd2],
        "S5 DAT_6fbb82c4 push 站恰 4（WRES-EV §2 钉+1）"
    );

    // S1 GetCursorPos / SetCursorPos IAT 站面
    assert_eq!(
        scan_ff15(&image, cursor_va::IAT_GETCURSORPOS),
        GETCURSORPOS_STATIONS,
        "S1 GetCursorPos IAT 站恰 7"
    );
    assert_eq!(
        scan_ff15(&image, cursor_va::IAT_SETCURSORPOS),
        SETCURSORPOS_STATIONS,
        "S1 SetCursorPos IAT 站恰 5"
    );

    // S8 WndProc 鼠标喂入 14 站全在 FUN_6f153710 1313B 体内＋缓存三写体 3 caller
    let feed_sites = scan_e8_callers(&image, cursor_va::FN_MOUSE_FEED);
    assert_eq!(
        feed_sites, WNDPROC_FEED_STATIONS,
        "S8 FUN_6f153650 E8 恰 14 站"
    );
    assert!(
        feed_sites
            .iter()
            .all(|&s| (cursor_va::FN_WNDPROC..cursor_va::FN_WNDPROC + 1313).contains(&s)),
        "FUN_6f153650 14 站全落 FUN_6f153710(1313B) 体内"
    );
    assert_eq!(
        scan_e8_callers(&image, cursor_va::FN_CACHE_WRITE),
        CACHE_WRITE_CALLERS,
        "S8 FUN_6f153df0 E8 恰 3 站"
    );

    // S9 mgr+0x4fc / mgr+0x500 modrm 站面与读写分型
    let scan_modrm = |disp: u32| -> Vec<(u32, String)> {
        scan_text_dword(&image, disp)
            .into_iter()
            .filter(|&(_, p1, p2)| {
                matches!(p1, 0x8b | 0x89)
                    || (matches!(p2, 0x8b | 0x89 | 0xc7 | 0x83) && (0x80..=0x87).contains(&p1))
            })
            .map(|(va, p1, p2)| (va, format!("{p2:02x}{p1:02x}")))
            .collect()
    };
    let s4fc = scan_modrm(speed_pref::MGR_OFF_4FC);
    let expect_4fc: Vec<(u32, String)> = speed_pref::STATIONS_4FC
        .iter()
        .map(|&(va, m)| (va, m.to_string()))
        .collect();
    assert_eq!(s4fc, expect_4fc, "S9 mgr+0x4fc modrm 站恰 6（R336 勘正：全 .text 零读站已翻正=SSE/push/mov 形在档，本表=R335 modrm 形机械面）");
    assert!(
        !s4fc.iter().any(|(_, m)| m.starts_with("8b")),
        "mgr+0x4fc modrm 形读站零（SSE/push/mov 形归 R336 读站谱）"
    );

    let s500 = scan_modrm(speed_pref::MGR_OFF_500);
    let expect_500: Vec<(u32, String)> = speed_pref::STATIONS_500
        .iter()
        .map(|&(va, m)| (va, m.to_string()))
        .collect();
    assert_eq!(s500, expect_500, "S9 mgr+0x500 modrm 站恰 6");
    let readers_500: Vec<u32> = s500
        .iter()
        .filter(|(_, m)| m.starts_with("8b"))
        .map(|&(va, _)| va)
        .collect();
    assert_eq!(
        readers_500,
        vec![speed_pref::READER_500_ONLY],
        "mgr+0x500 8b87 形站恰 0x6f7a798e（R336 勘正：异类 SEH 析构体 FUN_6f7a77a0，非速度因子读者）"
    );
}

// ===== 节 4：四原语与施加级链状态迁移真值表（增补③⑤） =====

#[test]
fn pan_band_primitives_and_tick_gate_truth_table() {
    let mut b = PanBand::default();
    assert!(!b.enabled, "BSS 基态使能门=false");
    assert_eq!(b.occupied, 0);
    assert_eq!(b.occupied_snapshot, 0);
    assert_eq!(b.acc1.to_bits(), 0);
    assert_eq!(b.acc2.to_bits(), 0);

    // wrapper 0x6f1c1f00 门：前置返 0 不写，非零才写
    b.enable_gated(false, true);
    assert!(!b.enabled, "gate_ok=false 零写入");
    b.enable_gated(true, true);
    assert!(b.enabled, "gate_ok=true 写入使能");

    // tick_gate 2×2 全组合
    assert!(!tick_gate(&PanBand::default(), false));
    assert!(!tick_gate(&PanBand::default(), true));
    assert!(!tick_gate(&b, false));
    assert!(tick_gate(&b, true));

    // 复位 FUN_6f27cf10：释放对 + acc1=0.5f(DAT_6fb593ec) + acc2=acc2_default(DAT_6fbb81d8 运行期 1.0f)
    b.occupied = 3;
    b.occupied_snapshot = 2;
    b.reset(1.0);
    assert_eq!(b.occupied, 0);
    assert_eq!(b.occupied_snapshot, 0);
    assert_eq!(
        b.acc1.to_bits(),
        ACC_CAP_BITS,
        "reset acc1=DAT_6fb593ec 0.5f"
    );
    assert_eq!(b.acc2.to_bits(), 1.0_f32.to_bits(), "reset acc2=1.0f 读数");
    assert!(b.enabled, "FUN_6f27cf10 不清使能门");

    // 备用时长 FUN_6f27cb00：acc1 ← backup_duration_source
    b.backup_duration_source = 0.25;
    b.backup_duration();
    assert_eq!(b.acc1.to_bits(), 0.25_f32.to_bits());

    // 拆解 FUN_6f27cc30：释放对 + 使能清零
    b.occupied = 1;
    b.occupied_snapshot = 1;
    b.teardown();
    assert_eq!(b.occupied, 0);
    assert_eq!(b.occupied_snapshot, 0);
    assert!(!b.enabled, "FUN_6f27cc30 清使能门 @0x6f27cc78");
}

#[test]
fn apply_accumulator_cap_and_four_arm_or_truth_table() {
    // 累加器步进与 min 钳（0.03f × 20 → 0.5f 精确位形）
    let mut b = PanBand {
        enabled: true,
        backup_duration_source: 0.125,
        ..PanBand::default()
    };
    let open = ApplyGates {
        occupied_user: false,
        session_live_not_paused: true,
        quickpos_ring_empty: false,
        obj84_getter_zero: false,
    };
    let first = b.apply(&open, (1234.5, -678.25));
    assert_eq!(first.acc1.to_bits(), PAN_PERIOD_BITS, "首步 acc1=0.03f");
    assert_eq!(
        first.route,
        ApplyRoute::TweenReapply {
            target: (1234.5, -678.25)
        },
        "目标缓存读数原样透传（无载荷钳）"
    );
    for _ in 0..19 {
        let step = b.apply(&open, (1234.5, -678.25));
        assert!(step.acc1 <= ACC_CAP);
    }
    assert_eq!(b.acc1.to_bits(), ACC_CAP_BITS, "饱和位形=0.5f 0x3f000000");

    // 四臂 OR 16 组合全覆：15 组 TweenReapply，唯一全假组落 BackupDuration
    let mut tween_count = 0usize;
    let mut backup_count = 0usize;
    for a in [false, true] {
        for c in [false, true] {
            for d in [false, true] {
                for e in [false, true] {
                    let expected_tween = a || c || d || e;
                    assert_eq!(pan_apply_tween(a, c, d, e), expected_tween);
                    let mut band_case = PanBand {
                        enabled: true,
                        acc1: 0.1,
                        backup_duration_source: 0.375,
                        ..PanBand::default()
                    };
                    let out = band_case.apply(
                        &ApplyGates {
                            occupied_user: a,
                            session_live_not_paused: c,
                            quickpos_ring_empty: d,
                            obj84_getter_zero: e,
                        },
                        (9.0, -4.0),
                    );
                    if expected_tween {
                        tween_count += 1;
                        assert_eq!(
                            out.route,
                            ApplyRoute::TweenReapply {
                                target: (9.0, -4.0)
                            }
                        );
                        assert_eq!(out.acc1.to_bits(), (0.1_f32 + PAN_PERIOD).to_bits());
                    } else {
                        backup_count += 1;
                        assert_eq!(out.route, ApplyRoute::BackupDuration);
                        assert_eq!(
                            out.acc1.to_bits(),
                            0.375_f32.to_bits(),
                            "全假臂落备用时长覆盖 acc1"
                        );
                    }
                }
            }
        }
    }
    assert_eq!((tween_count, backup_count), (15, 1));
}

#[test]
fn second_level_acc2_and_tail_reset() {
    let mut b = PanBand {
        enabled: true,
        occupied: 2,
        occupied_snapshot: 2,
        acc2: 0.98,
        ..PanBand::default()
    };
    let ro = SecondReadouts {
        acc2_cap_source: 1.0,
        chain_flags: CHAIN_FLAGS[2],
        acc2_reset_source: 2.0,
    };
    // acc2 < 1.0 → 累加并钳到 1.0；fbc==fc0 无尾复位
    let s1 = b.second_level(&ro);
    assert_eq!(s1.acc2.to_bits(), 1.0_f32.to_bits());
    assert_eq!(s1.chain_flags, 0x1000_0001);
    assert!(!s1.tail_acc2_reset);

    // acc2 >= 1.0 保持不增；fbc!=fc0 触发尾复位
    b.occupied = 3;
    let s2 = b.second_level(&ro);
    assert!(s2.tail_acc2_reset);
    assert_eq!(s2.acc2.to_bits(), 2.0_f32.to_bits());
}

// ===== 节 5：速度因子偏好映射与守卫边界（增补⑨） =====

#[test]
fn speed_pref_mapping_and_guard_boundaries() {
    assert_eq!(speed_pref::pref_map(0.0).to_bits(), 0.5_f32.to_bits());
    assert_eq!(speed_pref::pref_map(50.0).to_bits(), 1.0_f32.to_bits());
    assert_eq!(speed_pref::pref_map(100.0).to_bits(), 1.5_f32.to_bits());

    // |v| < 2.3841858e-7 → 1.0f 守卫
    for tiny in [0.0_f32, -0.0, 1e-7, -1e-7, 2.384_1857e-7, -2.384_1857e-7] {
        assert_eq!(
            speed_pref::setter_store(tiny).to_bits(),
            1.0_f32.to_bits(),
            "守卫阈内 {tiny:e} 归 1.0f"
        );
    }
    for kept in [2.384_186e-7_f32, -2.384_186e-7, 0.5, 1.0, 1.5] {
        assert_eq!(
            speed_pref::setter_store(kept).to_bits(),
            kept.to_bits(),
            "守卫阈外 {kept:e} 原值落槽"
        );
    }
}

// ===== 节 6：光标屏幕 xy 源链模型＋七通道排除声明（增补⑥⑧⑩） =====

#[test]
fn cursor_source_routing_feed_and_exclusions() {
    assert_eq!(message_route(WM_MOUSEMOVE), Some(MessageRoute::MouseMove));
    assert_eq!(message_route(WM_MOUSEWHEEL), Some(MessageRoute::Wheel));
    assert_eq!(
        message_route(WM_CAPTURECHANGED),
        Some(MessageRoute::CaptureChangedRefeed)
    );
    for wm in BUTTON_FAMILY {
        if wm == WM_MOUSEWHEEL {
            assert_eq!(message_route(wm), Some(MessageRoute::Wheel));
        } else {
            assert_eq!(
                message_route(wm),
                Some(MessageRoute::ButtonFamily),
                "按钮族 0x{wm:x}"
            );
        }
    }
    assert_eq!(message_route(0x0100), None, "WM_KEYDOWN 非光标路由面");

    let mut feed = CursorFeed::default();
    assert_eq!(feed.feed_mouse_move([320, 240, 0]), [320, 240, 0]);
    assert_eq!(feed.cache, [320, 240, 0]);
    assert_eq!(
        CursorFeed::capture_relative((400, 300), (320, 240)),
        (80, 60)
    );

    // 负结论与沿留声明守门
    assert_eq!(PRODUCER_EXCLUSIONS.len(), 7, "七通道排除表完备");
    assert_eq!(MOUSE_CACHE_READER_FAMILIES.len(), 4, "鼠标缓存读者四域");
    assert!(CAMERA_DOMAIN_ZERO_READERS.contains("零读者"));
    assert_eq!(cursor_cache::DAT_CACHE0_6FBDAB80, 0x6fbd_ab80);
    assert_eq!(cursor_cache::DAT_CURSOR_WORLD_6FBEDE80, 0x6fbe_de80);
}
