//! E-0206/E-0228 AUEvtContext 注册表活档锚测试（消费写码刀，零桥）。
//!
//! 断言面（docs/evidence/e0206.md 注册站收口节+深夜二班节 / e0228.md 事实①④）：
//! - "AUEvtContext" 名签串直读（FUN_6f0571a0 第二实参 VA）；
//! - boot 布防 CALL rel32 对合（FUN_6f027fb0+0xfe → FUN_6f057210）；
//! - 布防 thunk 尾跳真体（FUN_6f057210 → JMP FUN_6f05df90）；
//! - 互斥门 asm（MOV ECX,0x6f951d50; CALL FUN_6f155890；E-0228 事实①）；
//! - 查询体 disp32 直址锚（FUN_6f0578d0 体内 `DAT_6fbb8888` 走查读，raw 位点 0x6f057912）；
//! - 宿主 .data 区映像初值零页（CRT 构造前全零；E-0228 运行期 352B 全零对合）；
//! - 22 直址站点位带（registrar xref 全集区间形状）。

mod common;

use std::path::Path;

use common::sha256;
use war3::glue::evtctx::{self, targets};
use war3::pe::PeImage;

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn read_va(pe: &PeImage, va: u32, len: usize) -> Vec<u8> {
    let rva = pe.va_to_rva(va).expect("va mapped");
    pe.read(rva, len).expect("rva readable").to_vec()
}

fn u32le(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes(b[off..off + 4].try_into().unwrap())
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

#[test]
fn auevtcontext_name_string_anchor() {
    let (pe, _) = load_image();
    // FUN_6f0571a0 `Ordinal_403(param_1, s___AUEvtContext___6fb7b614, 0xfffffffe, 0)`
    // 名签串形：MSVC 名化前缀 `.__AUEvtContext` 或裸 `AUEvtContext`——断言含名域。
    let raw = read_va(&pe, targets::AUEVTCONTEXT_NAME_VA, 32);
    let text = String::from_utf8_lossy(&raw);
    assert!(text.contains("AUEvtContext"), "名签串未对合: {text:?}");
}

#[test]
fn boot_arm_call_rel32_matches_thunk() {
    let (pe, _) = load_image();
    // FUN_6f027fb0+0xfe = 0x6f0280ae: `CALL 0x6f057210`（E8 rel32）。
    let site = read_va(&pe, targets::BOOT_ARM_CALL_VA, 5);
    assert_eq!(site[0], 0xE8, "boot 布防点非 CALL");
    let next = targets::BOOT_ARM_CALL_VA + 5;
    let rel = u32le(&site, 1);
    let target = next.wrapping_add(rel);
    assert_eq!(target, targets::ARM_THUNK_VA, "boot 布防 rel32 目标");
}

#[test]
fn arm_thunk_tails_to_body() {
    let (pe, _) = load_image();
    // FUN_6f057210 伪码 = 单调用 `FUN_6f05df90(); return;`（首字节 0x55 PUSH EBP
    // =标准 prologue）。断言体首 16 字节窗内恰一处 rel32 转移（E8/E9）且目标=真体。
    let body = read_va(&pe, targets::ARM_THUNK_VA, 16);
    let mut hits = Vec::new();
    for i in 0..=body.len() - 5 {
        if body[i] == 0xE8 || body[i] == 0xE9 {
            let target = targets::ARM_THUNK_VA + (i as u32) + 5 + u32le(&body, i + 1);
            if target == targets::ARM_BODY_VA {
                hits.push((i, body[i]));
            }
        }
    }
    assert_eq!(
        hits.len(),
        1,
        "体窗内对 FUN_6f05df90 的转移应恰一处: {hits:?}"
    );
    assert_eq!(hits[0].1, 0xE9, "尾调应为 JMP（Ghidra 尾调折叠形）");
}

#[test]
fn boot_mutex_gate_asm_anchor() {
    let (pe, _) = load_image();
    // FUN_6f027fb0 头：`MOV ECX, 0x6f951d50`（B9 imm32）后 `CALL 0x6f155890`。
    let head = read_va(&pe, targets::BOOT_MUTEX_GATE_VA, 10);
    assert_eq!(head[0], 0xB9, "互斥门首指令非 MOV ECX,imm32");
    assert_eq!(
        u32le(&head, 1),
        targets::MUTEX_EVENT_NAME_VA,
        "事件名 imm32"
    );
    assert_eq!(head[5], 0xE8, "互斥门第二指令非 CALL");
    let rel = u32le(&head, 6);
    let target = targets::BOOT_MUTEX_GATE_VA + 10 + rel;
    assert_eq!(target, 0x6f15_5890, "互斥门 CreateEvent 探测体");
}

#[test]
fn lookup_body_disp32_walk_anchor() {
    let (pe, _) = load_image();
    // FUN_6f0578d0 体内走查读 `*(int *)(&DAT_6fbb8888 + uVar2 * 0xc)`
    // ——raw registrar xref 位点 0x6f057912 落体内；窗内必含 disp32 0x6fbb8888。
    let site = 0x6f05_7912u32;
    let window = read_va(&pe, site - 0x10, 0x20);
    let needle = 0x6fbb_8888u32.to_le_bytes();
    assert!(
        window.windows(4).any(|w| w == needle),
        "查询体窗内无 DAT_6fbb8888 disp32"
    );
}

#[test]
fn host_data_region_image_zeroed() {
    let (pe, bytes) = load_image();
    // 宿主单例 .data 区（锁组+桶组两 0x60 带）映像初值全零（CRT 构造前）。
    // 双态合规：可读带字节全零；不可读（VirtualSize>SizeOfRawData 的 BSS 型尾部）
    // =映像未携带初值，加载器零填充，同符预期。
    let check = |va: u32, label: &str| {
        if let Some(rva) = pe.va_to_rva(va) {
            if let Some(slice) = pe.read(rva, 0x60) {
                assert!(slice.iter().all(|&b| b == 0), "{label} 映像初值非零");
                return;
            }
            // 不可读：确认该 rva 超出文件携带范围（BSS 型），文件自身不裁断。
            let off = pe.rva_to_offset(rva);
            assert!(
                off.is_none() || off.unwrap() as usize + 0x60 > bytes.len(),
                "{label} 可映射但读失败=非 BSS 型异常"
            );
        }
    };
    check(targets::LOCK_ARRAY_VA, "锁组");
    check(targets::BUCKET_ARRAY_VA, "桶组");
}

#[test]
fn registrar_band_sites_shape() {
    let (pe, bytes) = load_image();
    // registrar xref 22 站区间形状：首尾站点位码可读（区间 0x6f057250..0x6f058060+）。
    let first = read_va(&pe, targets::BAND_QUERY_FIRST_VA, 4);
    let walker = read_va(&pe, targets::MAINLOOP_WALKER_VA, 4);
    assert!(!first.is_empty());
    assert!(!walker.is_empty());
    // 22 站直址引用计数（跨 0x6f057..0x6f058 带扫描 disp32 0x6fbb8888 出现次数）
    // ——保守窗（0x6f057250..0x6f0580a0）内出现次数 ≥ 20（raw 全集 21+1 主循环带外）。
    let lo = pe
        .rva_to_offset(pe.va_to_rva(0x6f05_7250).unwrap())
        .unwrap() as usize;
    let hi = pe
        .rva_to_offset(pe.va_to_rva(0x6f05_80a0).unwrap())
        .unwrap() as usize;
    let band = &bytes[lo..hi];
    let needle = 0x6fbb_8888u32.to_le_bytes();
    let count = band.windows(4).filter(|w| *w == needle).count();
    assert!(count >= 20, "带内直址站数 {count} < 20（raw 全集 21）");
}

#[test]
fn model_constants_self_consistent() {
    // 桶选/头地址/状态机三模型与 targets 自洽（纯语义面）。
    assert_eq!(evtctx::bucket_index(1), 1);
    assert_eq!(evtctx::bucket_head_va(0), targets::BUCKET_HEAD_BASE_VA);
    assert_eq!(targets::LOCK_ARRAY_VA, targets::HOST_SINGLETON_VA + 0x20);
    assert_eq!(targets::BUCKET_ARRAY_VA, targets::HOST_SINGLETON_VA + 0x80);
    assert_eq!(targets::BUCKET_HEAD_BASE_VA, targets::BUCKET_ARRAY_VA + 8);
    assert_eq!(evtctx::MENU_IDLE_BUCKETS.len(), 3);
    assert_eq!(evtctx::ARM_SITES.len(), 4);
}
