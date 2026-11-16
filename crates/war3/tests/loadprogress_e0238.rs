//! E-0238 Loading 进度值生产链字节锚测试（消费写码刀，零桥）。
//!
//! 断言面（`docs/evidence/e0238.md` 事实①-⑥；锚点直读
//! `evidence/summaries/e0238-anchors.txt`，sha256 `ac053868…`）：
//! - 就绪位门 `FUN_6f2b3590`：`CMP [0x6fbe5380],0` + `JZ` 直达收尾，非零才转 pump；
//! - 泵体 `FUN_6f2b4fd0`：零片/NaN 只挡累加（`JNP` 落 `+0x38`），高水位同步 +
//!   `target += slice`；体末 `RET 4` 在 `0x6f2b5050`，**体不调补间体**；
//! - 补间体 `FUN_6f2c1360`：state4 `FLDZ` 早退；`COMISS diff,0.01f` 分支快/慢步；
//!   `COMISS 1.0f,displayed` 后先存显示值再二选一乘满标度；
//! - 回调体 `LAB_6f2aec90`：屏对象空→写 0，否则 `CALL 补间体; FSTP [EDX]`；
//! - 帧推进体 `FUN_6f2b5054`：就绪则 `CALL 补间体; FSTP ST0` 丢弃返回值；
//! - 装载态设置体 `FUN_6f2e72b0`：`CALL FUN_6f186590` 取满标度 → `FSTP [0x6fbe56bc]`；
//! - 时间片站形扫描：36 站站形 / 43 站 CALL 全集 / imm 直方图；补间体 CALL 站恰 2。
//!
//! 地址约定：模块内 `FN_*` 为 **RVA**、`VA_*` 为 **绝对 VA**（与 `war3::loadsrc`
//! 既有约定一致），本测试用 [`va()`] 把前者抬成 VA 再读镜像。

mod common;

use std::path::Path;

use common::sha256;
use war3::loadsrc::progress as p;
use war3::pe::PeImage;

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

/// Game.dll 映像基址（E-0005/E-0010）。
const BASE: u32 = 0x6f00_0000;

/// RVA → VA（模块 `FN_*` 常量是 RVA）。
const fn va(rva: u32) -> u32 {
    BASE + rva
}

fn load_image() -> (PeImage<'static>, &'static [u8]) {
    let bytes = std::fs::read(Path::new(GAME_DLL)).expect("Game.dll readable");
    let digest = sha256(&bytes);
    let hex_digest: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(hex_digest, GAME_DLL_SHA256, "Game.dll 哈希门");
    let leaked: &'static [u8] = Box::leak(bytes.into_boxed_slice());
    let image = PeImage::parse(leaked).expect("PE parse");
    (image, leaked)
}

fn read_va(pe: &PeImage, va: u32, len: usize) -> Vec<u8> {
    let rva = pe.va_to_rva(va).expect("va mapped");
    pe.read(rva, len).expect("rva readable").to_vec()
}

fn u32_at(pe: &PeImage, va: u32) -> u32 {
    u32::from_le_bytes(read_va(pe, va, 4).try_into().unwrap())
}

/// `va` 处须为 `E8 rel32`，返回解出的目标 VA。
fn call_target(pe: &PeImage, va: u32) -> u32 {
    let b = read_va(pe, va, 5);
    assert_eq!(b[0], 0xE8, "{va:#010x} 非 CALL");
    let rel = i32::from_le_bytes(b[1..5].try_into().unwrap());
    (va as i64 + 5 + rel as i64) as u32
}

fn text_blob<'a>(pe: &PeImage<'a>) -> (u32, &'a [u8]) {
    let text = pe.section(".text").expect(".text");
    let blob = pe
        .read(text.virtual_address, text.raw_size as usize)
        .expect(".text readable");
    (text.virtual_address, blob)
}

/// `.text` 内所有 `E8 rel32` 指向 `target` 的站点 VA。
fn scan_callers(pe: &PeImage, target: u32) -> Vec<u32> {
    let (text_rva, blob) = text_blob(pe);
    let mut sites = Vec::new();
    for i in 0..blob.len().saturating_sub(5) {
        if blob[i] != 0xE8 {
            continue;
        }
        let rel = i32::from_le_bytes(blob[i + 1..i + 5].try_into().unwrap());
        let site = va(text_rva) + i as u32;
        if (site as i64 + 5 + rel as i64) as u32 == target {
            sites.push(site);
        }
    }
    sites
}

#[test]
fn module_address_convention_holds() {
    // FN_* 是 RVA（< 映像基址），VA_* 是绝对址（≥ 映像基址）
    for rva in [
        p::FN_PROGRESS_CALLBACK,
        p::FN_PROGRESS_PUMP,
        p::FN_PROGRESS_STEP,
        p::FN_FRAME_TICK,
        p::FN_LOADING_STATE_SET,
        p::FN_BAR_VALUE_QUERY,
    ] {
        assert!(rva < BASE, "FN_* 应为 RVA：{rva:#010x}");
    }
    for abs in [
        p::CALLBACK_BODY_VA,
        p::VA_PROGRESS_TARGET,
        p::VA_PROGRESS_DISPLAYED,
        p::VA_LOADING_READY,
        p::VA_BAR_FULL_SCALE,
        p::VA_STEP_FAST,
        p::VA_STEP_SLOW,
        p::VA_PROGRESS_FULL,
    ] {
        assert!(abs >= BASE, "VA_* 应为绝对址：{abs:#010x}");
    }
}

#[test]
fn ready_gate_cmp_and_early_exit() {
    let (pe, _) = load_image();
    let gate = va(p::FN_PROGRESS_CALLBACK);
    // 55 8b ec 83 3d <disp32> 00 74 10 —— CMP dword [0x6fbe5380],0; JZ +0x10
    assert_eq!(
        read_va(&pe, gate, 12),
        vec![0x55, 0x8B, 0xEC, 0x83, 0x3D, 0x80, 0x53, 0xBE, 0x6F, 0x00, 0x74, 0x10],
        "就绪位门形"
    );
    assert_eq!(
        u32::from_le_bytes(read_va(&pe, gate + 5, 4).try_into().unwrap()),
        p::VA_LOADING_READY
    );
    // JZ 落点即收尾 `POP EBP; RET 4`
    let epilogue = gate + 0x0C + 0x10;
    assert_eq!(read_va(&pe, epilogue, 4), vec![0x5D, 0xC2, 0x04, 0x00]);
    // 门通过后转 pump
    assert_eq!(call_target(&pe, gate + 0x17), va(p::FN_PROGRESS_PUMP));
}

#[test]
fn pump_zero_slice_gate_and_accumulation() {
    let (pe, _) = load_image();
    let pump = va(p::FN_PROGRESS_PUMP);
    // 零片/NaN 门：XORPS; UCOMISS; LAHF; TEST AH,0x44; JNP +0x25
    assert_eq!(
        read_va(&pe, pump + 0x08, 12),
        vec![0x0F, 0x57, 0xC0, 0x0F, 0x2E, 0xC8, 0x9F, 0xF6, 0xC4, 0x44, 0x7B, 0x25],
        "零片门形"
    );
    // 高水位：MOVSS XMM0,[537c] → COMISS [5378] → JBE +8 → MOVSS [5378],XMM0
    assert_eq!(
        read_va(&pe, pump + 0x14, 8),
        vec![0xF3, 0x0F, 0x10, 0x05, 0x7C, 0x53, 0xBE, 0x6F],
        "读目标值"
    );
    assert_eq!(
        read_va(&pe, pump + 0x1C, 7),
        vec![0x0F, 0x2F, 0x05, 0x78, 0x53, 0xBE, 0x6F],
        "目标 vs 显示"
    );
    assert_eq!(read_va(&pe, pump + 0x23, 2), vec![0x76, 0x08]);
    assert_eq!(
        read_va(&pe, pump + 0x25, 8),
        vec![0xF3, 0x0F, 0x11, 0x05, 0x78, 0x53, 0xBE, 0x6F],
        "显示值抬到目标"
    );
    // 累加：ADDSS XMM0,XMM1 → MOVSS [537c],XMM0
    assert_eq!(read_va(&pe, pump + 0x2D, 4), vec![0xF3, 0x0F, 0x58, 0xC1]);
    assert_eq!(
        read_va(&pe, pump + 0x31, 8),
        vec![0xF3, 0x0F, 0x11, 0x05, 0x7C, 0x53, 0xBE, 0x6F],
        "目标累加落库"
    );
    // disp32 与 VA_* 常量对合
    assert_eq!(p::VA_PROGRESS_TARGET, 0x6fbe_537c);
    assert_eq!(p::VA_PROGRESS_DISPLAYED, 0x6fbe_5378);
}

#[test]
fn pump_ends_before_tween_and_never_calls_it() {
    let (pe, _) = load_image();
    // pump 体收尾：0x6f2b5050 = POP EBP; RET 4
    assert_eq!(read_va(&pe, 0x6f2b5050, 4), vec![0x5D, 0xC2, 0x04, 0x00]);
    // 体内（0x6f2b4fd0..0x6f2b5054）无 CALL 补间体
    let (text_rva, blob) = text_blob(&pe);
    let tween = va(p::FN_PROGRESS_STEP);
    for addr in va(p::FN_PROGRESS_PUMP)..0x6f2b5054 {
        let off = (addr - va(text_rva)) as usize;
        if blob[off] != 0xE8 {
            continue;
        }
        let rel = i32::from_le_bytes(blob[off + 1..off + 5].try_into().unwrap());
        assert_ne!(
            (addr as i64 + 5 + rel as i64) as u32,
            tween,
            "pump 体内不应调补间体（{addr:#010x}）"
        );
    }
}

#[test]
fn tween_state_four_early_out() {
    let (pe, _) = load_image();
    // 55 8b ec 51 | 83 b9 68 01 00 00 04 | 75 06 | d9 ee (FLDZ) | 8b e5 5d c3
    assert_eq!(
        read_va(&pe, va(p::FN_PROGRESS_STEP), 0x13),
        vec![
            0x55, 0x8B, 0xEC, 0x51, 0x83, 0xB9, 0x68, 0x01, 0x00, 0x00, 0x04, 0x75, 0x06, 0xD9,
            0xEE, 0x8B, 0xE5, 0x5D, 0xC3
        ],
        "state4 早退形"
    );
}

#[test]
fn tween_step_branches_and_constants() {
    let (pe, _) = load_image();
    let tween = va(p::FN_PROGRESS_STEP);
    // 取 target / displayed / 0.01f
    assert_eq!(
        read_va(&pe, tween + 0x13, 8),
        vec![0xF3, 0x0F, 0x10, 0x05, 0x7C, 0x53, 0xBE, 0x6F]
    );
    assert_eq!(
        read_va(&pe, tween + 0x1B, 8),
        vec![0xF3, 0x0F, 0x10, 0x0D, 0x78, 0x53, 0xBE, 0x6F]
    );
    assert_eq!(
        read_va(&pe, tween + 0x23, 8),
        vec![0xF3, 0x0F, 0x10, 0x15, 0x1C, 0xBE, 0x95, 0x6F],
        "0.01f 快进步长"
    );
    // diff = target − displayed；COMISS diff, 0.01f；JBE → 慢步
    assert_eq!(read_va(&pe, tween + 0x2B, 4), vec![0xF3, 0x0F, 0x5C, 0xC1]);
    assert_eq!(read_va(&pe, tween + 0x2F, 3), vec![0x0F, 0x2F, 0xC2]);
    assert_eq!(read_va(&pe, tween + 0x32, 2), vec![0x76, 0x06]);
    // 快进 +0.01（xmm2）；慢步 +[0x6f956678]
    assert_eq!(read_va(&pe, tween + 0x34, 4), vec![0xF3, 0x0F, 0x58, 0xCA]);
    assert_eq!(
        read_va(&pe, tween + 0x3A, 8),
        vec![0xF3, 0x0F, 0x58, 0x0D, 0x78, 0x66, 0x95, 0x6F],
        "0.001f 慢步"
    );
    // 常量内容（.rdata 直读）：0.01f / 0.001f / 1.0f，与模型常量位形对合
    assert_eq!(u32_at(&pe, p::VA_STEP_FAST), 0x3C23_D70A);
    assert_eq!(u32_at(&pe, p::VA_STEP_SLOW), 0x3A83_126F);
    assert_eq!(u32_at(&pe, p::VA_PROGRESS_FULL), 0x3F80_0000);
    assert_eq!(p::STEP_FAST.to_bits(), u32_at(&pe, p::VA_STEP_FAST));
    assert_eq!(p::STEP_SLOW.to_bits(), u32_at(&pe, p::VA_STEP_SLOW));
    assert_eq!(p::PROGRESS_FULL.to_bits(), u32_at(&pe, p::VA_PROGRESS_FULL));
}

#[test]
fn tween_cap_select_and_full_scale_multiply() {
    let (pe, _) = load_image();
    let tween = va(p::FN_PROGRESS_STEP);
    // 1.0f 比较 → 先存显示值（不封顶）→ JBE 二选一
    assert_eq!(
        read_va(&pe, tween + 0x42, 8),
        vec![0xF3, 0x0F, 0x10, 0x05, 0x8C, 0x0D, 0x95, 0x6F],
        "读 1.0f"
    );
    assert_eq!(read_va(&pe, tween + 0x4A, 3), vec![0x0F, 0x2F, 0xC1]);
    assert_eq!(
        read_va(&pe, tween + 0x4D, 8),
        vec![0xF3, 0x0F, 0x11, 0x0D, 0x78, 0x53, 0xBE, 0x6F],
        "先存显示值"
    );
    assert_eq!(read_va(&pe, tween + 0x55, 2), vec![0x76, 0x12]);
    // 两支都 FLD 满标度；未封顶支乘显示值，封顶支乘立即数 1.0f
    assert_eq!(
        read_va(&pe, tween + 0x57, 6),
        vec![0xD9, 0x05, 0xBC, 0x56, 0xBE, 0x6F],
        "FLD 满标度（未封顶支）"
    );
    assert_eq!(
        read_va(&pe, tween + 0x5D, 8),
        vec![0xF3, 0x0F, 0x11, 0x4D, 0xFC, 0xD8, 0x4D, 0xFC],
        "满标度 × 显示值"
    );
    assert_eq!(
        read_va(&pe, tween + 0x69, 15),
        vec![
            0xD9, 0x05, 0xBC, 0x56, 0xBE, 0x6F, 0xC7, 0x45, 0xFC, 0x00, 0x00, 0x80, 0x3F, 0xD8,
            0x4D
        ],
        "满标度 × 1.0f（0x3f800000）"
    );
    // 两支各自 RET 后为 cc 填充（未封顶支 0x6f2c13c7、封顶支 0x6f2c13c9+）
    assert_eq!(read_va(&pe, tween + 0x67, 2), vec![0x5D, 0xC3]);
    assert_eq!(read_va(&pe, tween + 0x7D, 3), vec![0xCC; 3]);
    assert_eq!(p::VA_BAR_FULL_SCALE, 0x6fbe_56bc);
}

#[test]
fn callback_body_writes_out_param() {
    let (pe, _) = load_image();
    assert_eq!(
        read_va(&pe, p::CALLBACK_BODY_VA, 20),
        vec![
            0x56, 0x8B, 0xF2, 0x85, 0xC9, 0x75, 0x06, 0x89, 0x0E, 0x5E, 0xC2, 0x04, 0x00, 0xE8,
            0xBE, 0x26, 0x01, 0x00, 0xD9, 0x1E
        ],
        "回调体形（屏空→写 0；否则 CALL 补间; FSTP [EDX]）"
    );
    assert_eq!(call_target(&pe, 0x6f2aec9d), va(p::FN_PROGRESS_STEP));
    // FSTP dword [EDX] = d9 1e，唯一真消费返回值处
    assert_eq!(read_va(&pe, 0x6f2aeca2, 2), vec![0xD9, 0x1E]);
}

#[test]
fn frame_tick_discards_tween_result() {
    let (pe, data) = load_image();
    let tick = va(p::FN_FRAME_TICK);
    // mov ecx,[5380] | test ecx,ecx | jz +7 | CALL 补间 | dd d8 (FSTP ST0) | xor ecx,ecx | CALL
    assert_eq!(
        read_va(&pe, tick, 20),
        vec![
            0x8B, 0x0D, 0x80, 0x53, 0xBE, 0x6F, 0x85, 0xC9, 0x74, 0x07, 0xE8, 0xFD, 0xC2, 0x00,
            0x00, 0xDD, 0xD8, 0x33, 0xC9, 0xE8
        ],
        "帧推进体形"
    );
    assert_eq!(
        u32::from_le_bytes(read_va(&pe, tick + 2, 4).try_into().unwrap()),
        p::VA_LOADING_READY,
        "同一就绪位全局"
    );
    assert_eq!(call_target(&pe, tick + 0x0A), va(p::FN_PROGRESS_STEP));
    assert_eq!(
        read_va(&pe, tick + 0x0F, 2),
        vec![0xDD, 0xD8],
        "FSTP ST0 丢弃"
    );
    // 静态到达面：CALL 站与绝对指针引用均 0 处（到达面未定，见档未决①）
    assert!(scan_callers(&pe, tick).is_empty(), "无静态 CALL 站");
    let needle = tick.to_le_bytes();
    assert_eq!(
        data.windows(4).filter(|w| *w == needle).count(),
        0,
        "无绝对指针引用"
    );
}

#[test]
fn state_set_installs_bar_value_and_full_scale() {
    let (pe, _) = load_image();
    assert_eq!(call_target(&pe, 0x6f2e734a), va(p::FN_BAR_VALUE_QUERY));
    assert_eq!(
        read_va(&pe, 0x6f2e7351, 6),
        vec![0xD9, 0x1D, 0xBC, 0x56, 0xBE, 0x6F],
        "FSTP 满标度落 0x6fbe56bc"
    );
    let sites = scan_callers(&pe, va(p::FN_LOADING_STATE_SET));
    assert!(sites.contains(&0x6f2bd4d2), "槽55 尾调设置体：{sites:x?}");
    assert!(sites.len() >= 5, "设置体 CALL 站数 {sites:x?}");
}

#[test]
fn slice_station_shape_and_histogram() {
    let (pe, _) = load_image();
    let (text_rva, blob) = text_blob(&pe);
    let callback = va(p::FN_PROGRESS_CALLBACK);
    let mut stations: Vec<(u32, u32)> = Vec::new();
    for i in 0..blob.len().saturating_sub(12) {
        if blob[i..i + 4] != [0x51, 0xC7, 0x04, 0x24] || blob[i + 8] != 0xE8 {
            continue;
        }
        let rel = i32::from_le_bytes(blob[i + 9..i + 13].try_into().unwrap());
        let site = va(text_rva) + i as u32;
        if (site as i64 + 13 + rel as i64) as u32 == callback {
            stations.push((
                site,
                u32::from_le_bytes(blob[i + 4..i + 8].try_into().unwrap()),
            ));
        }
    }
    assert_eq!(stations.len(), 36, "站形总数");
    // 站点按地址升序，首个在 FUN_6f1c5bb0 序言后，片值 0.01f
    assert_eq!(stations[0].0, 0x6f1c5bed);
    assert_eq!(stations[0].1, 0x3C23_D70A);
    let mut hist = std::collections::BTreeMap::new();
    for (_, imm) in &stations {
        *hist.entry(*imm).or_insert(0usize) += 1;
    }
    let expect = [
        (0x0000_0000u32, 23usize),
        (0x3C23_D70A, 1),
        (0x3CA3_D70A, 1),
        (0x3D4C_CCCD, 1),
        (0x3DCC_CCCD, 6),
        (0x3E4C_CCCD, 1),
        (0x3E80_0000, 1),
        (0x3E8F_5C29, 1),
        (0x3E99_999A, 1),
    ];
    assert_eq!(hist.len(), expect.len(), "{hist:x?}");
    for (imm, count) in expect {
        assert_eq!(hist.get(&imm).copied(), Some(count), "imm {imm:#010x}");
    }
    // 43 站 CALL 全集（36 站形 + 7 站其它实参形式）
    assert_eq!(scan_callers(&pe, callback).len(), 43);
    // 模型表与实测直方图同域
    for (_, imm) in &stations {
        let f = f32::from_bits(*imm);
        assert!(
            p::SLICE_STATIONS.iter().any(|v| v.to_bits() == f.to_bits()),
            "站值 {f} 不在 SLICE_STATIONS"
        );
    }
}

#[test]
fn tween_has_exactly_two_call_sites() {
    let (pe, _) = load_image();
    assert_eq!(
        scan_callers(&pe, va(p::FN_PROGRESS_STEP)),
        vec![0x6f2aec9d, 0x6f2b505e],
        "补间体 CALL 站：回调体消费 / 帧推进体丢弃"
    );
    assert_eq!(
        scan_callers(&pe, va(p::FN_PROGRESS_PUMP)),
        vec![0x6f2b35a7],
        "pump 唯一入口"
    );
}

#[test]
fn model_matches_anchored_semantics() {
    // 值面语义（不读镜像，纯模型）：与上面字节锚定的分支一一对应。
    let mut pr = p::LoadingProgress::new(1.0);
    pr.set_ready(true);
    pr.pump(p::SLICE_STEP); // 目标 0.1
    assert_eq!(pr.step(), 0.01, "差 >0.01 → 快进 0.01");
    assert!(p::budget_seconds(&[10, 20, 30]) > p::BUDGET_BASE);
}
