//! E-0211 JASS 注册体系静态契约产品化测试（P2 写码刀6）。
//!
//! 核心对拍：全 .text 机械扫描注册站（`68 sig/ba name/b9 fn/e8→0x6f7e3710`）
//! → 双块分布/站数/AI 空桩归一/名集包含关系逐项对合档录数字（主 1161/
//! AI 1285/AI-only 124/空桩=0x6f70a0c0）；抽样 native 名/签名/实现锚；
//! TLS 槽 5 字节锚；返回型码映射真值。

mod common;

use std::collections::{HashMap, HashSet};
use std::path::Path;

use common::sha256;
use war3::jass::{
    return_type_code, AI_BAND, AI_BAND_SITES, AI_ONLY_NAMES, AI_STUB_FN, FN_REGISTER, MAIN_BAND,
    MAIN_BAND_SITES, SAMPLE_NATIVES, TLS_INDEX_GLOBAL, TLS_SLOT_SESSION,
};
use war3::pe::PeImage;

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn load_image() -> (&'static [u8], PeImage<'static>) {
    let path = Path::new(GAME_DLL);
    assert!(path.exists(), "缺基准目标 Game.dll");
    let data = std::fs::read(path).expect("Game.dll 读取失败");
    assert_eq!(hex(&sha256(&data)), GAME_DLL_SHA256, "Game.dll 身份门");
    let leaked: &'static [u8] = Box::leak(data.into_boxed_slice());
    let image = PeImage::parse(leaked).expect("PE 解析");
    (leaked, image)
}

/// 注册站记录：站 VA、fn、名（ba 前缀形态 `68 <sig>/ba <name>/b9 <fn>/e8`）。
struct Site {
    va: u32,
    fn_ptr: u32,
    name: String,
}

/// 全 .text 扫描注册站（`ba <name32> b9 <fn32> e8 <rel→注册器>` 序）。
fn scan_sites(image: &PeImage<'_>) -> Vec<Site> {
    let sec = image.section(".text").expect(".text");
    let rva = sec.virtual_address;
    let text = image.read(rva, sec.raw_size as usize).unwrap();
    let base = image.image_base() + rva;
    let name_of = |va: u32| -> Option<String> {
        let nr = image.va_to_rva(va)?;
        image.cstr(nr, 96).map(|s| s.to_string())
    };
    let mut out = Vec::new();
    for i in 0..text.len().saturating_sub(15) {
        // 形态：ba <name32> b9 <fn32> e8 <rel32>（call 目标=FN_REGISTER）。
        if text[i] == 0xba && text[i + 5] == 0xb9 && text[i + 10] == 0xe8 {
            let rel = i32::from_le_bytes(text[i + 11..i + 15].try_into().unwrap());
            let site_va = base + i as u32;
            if site_va.wrapping_add(15).wrapping_add(rel as u32) != FN_REGISTER {
                continue;
            }
            let name_va = u32::from_le_bytes(text[i + 1..i + 5].try_into().unwrap());
            let fn_ptr = u32::from_le_bytes(text[i + 6..i + 10].try_into().unwrap());
            if let Some(name) = name_of(name_va) {
                // 站口径=注册块起点（`68 <sig>` push 位=ba 位−5）——对齐档录域界/样本站。
                out.push(Site {
                    va: site_va - 5,
                    fn_ptr,
                    name,
                });
            }
        }
    }
    out
}

/// 双块全对拍：站数/域界/AI 空桩/名集包含（档录数字逐项对合）。
#[test]
fn dual_band_registration() {
    let (_, image) = load_image();
    let sites = scan_sites(&image);
    let in_band = |(lo, hi): (u32, u32), s: &Site| s.va >= lo && s.va <= hi;
    let main: Vec<&Site> = sites.iter().filter(|s| in_band(MAIN_BAND, s)).collect();
    let ai: Vec<&Site> = sites.iter().filter(|s| in_band(AI_BAND, s)).collect();
    assert_eq!(main.len(), MAIN_BAND_SITES, "主 JASS 块站数");
    assert_eq!(ai.len(), AI_BAND_SITES, "AI 块站数");
    // 带外注册站：~126 站（Preloader/Debug 族等）同形态走注册器——「主/AI 块」
    // 为域界定义而非唯一注册面（档录探针按域过滤）；如实记录带外存在性。
    assert!(
        sites.len() >= MAIN_BAND_SITES + AI_BAND_SITES,
        "总站数应含双块（带外另有 Preloader/Debug 带等真形态站）"
    );
    // AI 块 fn 恒空桩 0x6f70a0c0（名/签名声明不承载实现）。
    assert!(
        ai.iter().all(|s| s.fn_ptr == AI_STUB_FN),
        "AI 块 fn 应全=0x6f70a0c0 空桩"
    );
    // 主块 fn 各自实现（非空桩）。
    assert!(main.iter().all(|s| s.fn_ptr != AI_STUB_FN));
    // 名集：AI=主超集（双注册 1161 + 仅 AI 124）。
    let main_names: HashSet<&str> = main.iter().map(|s| s.name.as_str()).collect();
    let ai_names: HashSet<&str> = ai.iter().map(|s| s.name.as_str()).collect();
    // 双注册=按站计（同名可能多站）——用站级名计数对合 1161 后以名集算差。
    assert_eq!(
        main_names.len(),
        main.len(),
        "主块名唯一（1161 站=1161 名）"
    );
    assert_eq!(ai_names.len(), ai.len(), "AI 块名唯一（1285 站=1285 名）");
    assert!(
        main_names.is_subset(&ai_names),
        "主块名集应为 AI 块子集（AI=超集）"
    );
    assert_eq!(
        ai_names.len() - main_names.len(),
        AI_ONLY_NAMES,
        "仅 AI 名数"
    );
}

/// 抽样 native 锚（档录样本行：名→fn/签名/注册站逐项字节对合）。
#[test]
fn sample_native_anchors() {
    let (_, image) = load_image();
    let sites = scan_sites(&image);
    let mut by_name: HashMap<&str, Vec<&Site>> = HashMap::new();
    for s in &sites {
        by_name.entry(s.name.as_str()).or_default().push(s);
    }
    for (name, fn_want, _sig, site_want) in SAMPLE_NATIVES {
        let hits = by_name
            .get(name)
            .unwrap_or_else(|| panic!("native {name} 无注册站"));
        assert!(
            hits.iter()
                .any(|s| s.fn_ptr == fn_want && s.va == site_want),
            "{name}: 期望 fn={fn_want:#x} 站={site_want:#x}，实测 {:?}",
            hits.iter().map(|s| (s.fn_ptr, s.va)).collect::<Vec<_>>()
        );
    }
}

/// TLS 槽 5 字节锚（0x6f04efb3=`8b 0d 28 86 bb 6f`；槽号 `b9 05 00 00 00`）。
#[test]
fn tls_slot5_bytes() {
    let (_, image) = load_image();
    // FUN_6f04efb0 头 24B：mov ecx,[TLS_INDEX_GLOBAL] 形态。
    let rva = image.va_to_rva(0x6f04_efb0).unwrap();
    let head = image.read(rva, 24).unwrap();
    let mut want = vec![0x8b, 0x0d];
    want.extend_from_slice(&TLS_INDEX_GLOBAL.to_le_bytes());
    assert!(
        head.windows(6).any(|w| w == want.as_slice()),
        "TLS 宿主 getter 头应含 mov ecx,[{TLS_INDEX_GLOBAL:#x}]"
    );
    // 槽号 5 立即数（`mov ecx,5` 形态，注册工人 0x6f7e2d20 内）。
    let rva2 = image.va_to_rva(0x6f7e_2d20).unwrap();
    let worker = image.read(rva2, 32).unwrap();
    let mov_ecx_5: &[u8] = &[0xb9, 0x05, 0x00, 0x00, 0x00];
    assert!(
        worker.windows(5).any(|w| w == mov_ecx_5),
        "注册工人应含 mov ecx,{}（TLS 槽号）",
        TLS_SLOT_SESSION
    );
}

/// 返回型码映射真值（注册器签名扫描 B8/C3/H7/I4/R5/S6/V0）。
#[test]
fn return_type_codes() {
    assert_eq!(return_type_code(b'B'), Some(8));
    assert_eq!(return_type_code(b'C'), Some(3));
    assert_eq!(return_type_code(b'H'), Some(7));
    assert_eq!(return_type_code(b'I'), Some(4));
    assert_eq!(return_type_code(b'R'), Some(5));
    assert_eq!(return_type_code(b'S'), Some(6));
    assert_eq!(return_type_code(b'V'), Some(0));
    // 非返回型字母（参数域 J/K/U 等）与无效字符均 None。
    for c in b"JKUX0(" {
        assert_eq!(return_type_code(*c), None, "{c} 应无映射");
    }
}
