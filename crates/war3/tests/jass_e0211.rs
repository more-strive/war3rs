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
    native, return_type_code, AI_BAND, AI_BAND_SITES, AI_ONLY_NAMES, AI_STUB_FN, BAND_SITES_TOTAL,
    DUAL_NAMES, FN_REGISTER, MAIN_BAND, MAIN_BAND_SITES, NATIVE_NAMES, NATIVE_TABLE,
    SAMPLE_NATIVES, TLS_INDEX_GLOBAL, TLS_SLOT_SESSION,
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

/// 注册站记录：站 VA、fn、名、签名（`68 <sig>/ba <name>/b9 <fn>/e8` 全形）。
/// 签名为刀14 扩展（全表 sig 对合消费；空签名=空串）。
struct Site {
    va: u32,
    fn_ptr: u32,
    name: String,
    sig: String,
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
    let sig_of = |va: u32| -> String {
        match image.va_to_rva(va) {
            Some(nr) => image
                .cstr(nr, 96)
                .map(|s| s.to_string())
                .unwrap_or_default(),
            None => String::new(),
        }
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
            // `68 <sig>` push 位=ba 位−5（注册块起点）；缺失/越界=空签名。
            let sig_va = if i >= 5 && text[i - 5] == 0x68 {
                u32::from_le_bytes(text[i - 4..i].try_into().unwrap())
            } else {
                0
            };
            if let Some(name) = name_of(name_va) {
                // 站口径=注册块起点（`68 <sig>` push 位=ba 位−5）——对齐档录域界/样本站。
                out.push(Site {
                    va: site_va - 5,
                    fn_ptr,
                    name,
                    sig: if sig_va != 0 {
                        sig_of(sig_va)
                    } else {
                        String::new()
                    },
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

/// 刀14 全表对拍：嵌入表 1291 唯一名 ↔ 机械扫描 2458 站逐名/逐值/逐签名。
#[test]
fn native_table_full_agreement() {
    let (_, image) = load_image();
    let sites = scan_sites(&image);
    let in_band = |(lo, hi): (u32, u32), s: &Site| s.va >= lo && s.va <= hi;
    let main: Vec<&Site> = sites.iter().filter(|s| in_band(MAIN_BAND, s)).collect();
    let ai: Vec<&Site> = sites.iter().filter(|s| in_band(AI_BAND, s)).collect();
    assert_eq!(main.len(), MAIN_BAND_SITES, "主带站数（勘正口径）");
    assert_eq!(ai.len(), AI_BAND_SITES, "AI 带站数（勘正口径）");
    assert_eq!(main.len() + ai.len(), BAND_SITES_TOTAL);
    // 表形：唯一名 1291=双注册 1167+仅 AI 124；名字序（binary_search 前提）。
    assert_eq!(NATIVE_TABLE.len(), NATIVE_NAMES);
    assert_eq!(
        NATIVE_TABLE.iter().filter(|e| e.ai_only).count(),
        AI_ONLY_NAMES,
        "仅 AI 名数"
    );
    assert_eq!(
        NATIVE_TABLE.iter().filter(|e| !e.ai_only).count(),
        DUAL_NAMES
    );
    assert!(
        NATIVE_TABLE.windows(2).all(|w| w[0].name < w[1].name),
        "表应严格按名字序（且无重名）"
    );
    // 正向：表逐行 ↔ 扫描站（双注册 fn/sig 全等；仅 AI=空桩且不在主带）。
    let main_by: HashMap<&str, &Site> = main.iter().map(|s| (s.name.as_str(), *s)).collect();
    let ai_by: HashMap<&str, &Site> = ai.iter().map(|s| (s.name.as_str(), *s)).collect();
    for e in &NATIVE_TABLE {
        if e.ai_only {
            assert!(
                !main_by.contains_key(e.name),
                "{} 应仅 AI（主带不得有名）",
                e.name
            );
            let s = ai_by
                .get(e.name)
                .unwrap_or_else(|| panic!("{} AI 带缺站", e.name));
            assert_eq!(s.fn_ptr, e.fn_va, "{} AI fn", e.name);
            assert_eq!(s.fn_ptr, AI_STUB_FN, "{} 应为空桩", e.name);
            assert_eq!(s.sig, e.sig, "{} AI sig", e.name);
        } else {
            let s = main_by
                .get(e.name)
                .unwrap_or_else(|| panic!("{} 主带缺站", e.name));
            assert_eq!(s.fn_ptr, e.fn_va, "{} fn", e.name);
            assert_eq!(s.sig, e.sig, "{} 主带 sig", e.name);
            // 双注册签名主/AI 一致（转录时并集校验的测试侧复证）。
            assert_eq!(ai_by[e.name].sig, e.sig, "{} 双注册 sig 一致", e.name);
        }
    }
    // 反向：主带 1167 站每名都在表（全消费闭合）；AI 带名集=表全集。
    assert_eq!(main_by.len(), DUAL_NAMES);
    for name in main_by.keys() {
        assert!(native(name).is_some(), "{name} 表缺名");
    }
    assert_eq!(ai_by.len(), NATIVE_NAMES, "AI 带唯一名=表全集");
    // 查询原语：命中/未注册名。
    assert!(native("Deg2Rad").is_some());
    assert_eq!(native("__NoSuchNative__"), None);
}

/// 刀14 转录锚：摘要首尾行+勘正六名（fn 扫描导出值+sig 尾分号变体）+仅 AI
/// 样本+ret_code 整合（变体 sig 同解析）。
#[test]
fn native_table_transcription_anchors() {
    // 摘要 E1 首行（idx0 site 0x6f1e9a55）与末行（idx1160 site 0x6f1ef56d）。
    let d = native("Deg2Rad").expect("Deg2Rad");
    assert_eq!((d.fn_va, d.sig), (0x6f1d_f360, "(R)R"));
    let p = native("Preloader").expect("Preloader");
    assert_eq!((p.fn_va, p.sig), (0x6f1f_2190, "(S)V"));
    // 勘正六名（摘要 E1/E2 缺漏；fn=本刀扫描导出；sig=单字母返回型+尾分号变体
    // ——v3 探针 SIGRE 拒收的漏计机制实证，表存原串）。
    for (name, fn_want, sig) in [
        ("LoadBoolean", 0x6f1f_04d0, "(Hhashtable;II)B;"),
        ("LoadInteger", 0x6f1f_0710, "(Hhashtable;II)I;"),
        ("LoadReal", 0x6f1f_0890, "(Hhashtable;II)R;"),
        ("LoadStr", 0x6f1f_0a50, "(Hhashtable;II)S;"),
        ("GetTournamentFinishNowRule", 0x6f1e_5ae0, "()I;"),
        ("GetTournamentFinishSoonTimeRemaining", 0x6f1e_5b10, "()R;"),
    ] {
        let e = native(name).unwrap_or_else(|| panic!("{name} 勘正名缺"));
        assert_eq!(e.fn_va, fn_want, "{name} fn");
        assert_eq!(e.sig, sig, "{name} sig");
        assert!(!e.ai_only, "{name} 应双注册");
    }
    // 仅 AI 样本（E2 独有名族，fn 恒空桩）。
    let a = native("AddAssault").expect("AddAssault");
    assert!(a.ai_only);
    assert_eq!(a.fn_va, AI_STUB_FN);
    // ret_code 整合：常规 sig 与尾分号变体同解析（')' 后首字母）。
    assert_eq!(native("Deg2Rad").unwrap().ret_code(), Some(5));
    assert_eq!(native("CreateTrigger").unwrap().ret_code(), Some(7));
    assert_eq!(native("LoadBoolean").unwrap().ret_code(), Some(8));
    assert_eq!(
        native("GetTournamentFinishNowRule").unwrap().ret_code(),
        Some(4)
    );
    assert_eq!(native("PauseGame").unwrap().ret_code(), Some(0));
    // 刀14 勘误复证：TriggerRegisterPlayerUnitEvent sig=全串（刀6 SAMPLE_NATIVES
    // 原记 ""=转录笔误；摘要 L221/L1384+Rust 扫描实读一致）；返回型 Hevent;=码 7。
    let te = native("TriggerRegisterPlayerUnitEvent").unwrap();
    assert_eq!(
        te.sig,
        "(Htrigger;Hplayer;Hplayerunitevent;Hboolexpr;)Hevent;"
    );
    assert_eq!(te.ret_code(), Some(7));
}

// ===== 增补J1 消费：编译错误指针表契约（0x6fb68ae8×49） =====

#[test]
fn compile_error_table_contract() {
    use war3::jass::compiler::{
        error_text, COMPILE_ERROR_TABLE, ERROR_TABLE_BASE, ERROR_TABLE_END, ERROR_TABLE_ROWS,
        ERROR_TABLE_STRIDE, FN_ERROR_TABLE_LOOKUP,
    };
    // 结构：49 行；行址恰为 0x6fb68ae8..0x6fb68d28、stride 0xC 严格单调。
    assert_eq!(COMPILE_ERROR_TABLE.len(), ERROR_TABLE_ROWS);
    assert_eq!(ERROR_TABLE_ROWS, 49);
    assert_eq!(COMPILE_ERROR_TABLE[0].row_va, ERROR_TABLE_BASE);
    assert_eq!(
        COMPILE_ERROR_TABLE[ERROR_TABLE_ROWS - 1].row_va,
        ERROR_TABLE_END
    );
    for w in COMPILE_ERROR_TABLE.windows(2) {
        assert_eq!(w[1].row_va - w[0].row_va, ERROR_TABLE_STRIDE);
    }
    // 码域：枚举 0x02..=0x30 每码恰一行 + x=0 行 + 尾哨兵 0x7f800000。
    let mut codes: Vec<u32> = COMPILE_ERROR_TABLE.iter().map(|e| e.code).collect();
    codes.sort_unstable();
    let mut expect: Vec<u32> = (0x02..=0x30).chain([0, 0x7f80_0000]).collect();
    expect.sort_unstable();
    assert_eq!(codes, expect);
    // 查表原语（FUN_6f1e03f0 线性首匹配同序）样本锚。
    assert_eq!(error_text(0x02), Some("unknown compile error on line %d"));
    assert_eq!(error_text(0x03), Some("syntax error on line %d"));
    assert_eq!(
        error_text(0x2f),
        Some("unregistered native function on line %d")
    );
    assert_eq!(
        error_text(0x24),
        Some("invalid argument type '%s' in call on line %d")
    );
    assert_eq!(
        error_text(0x25),
        Some("invalid number of arguments in call on line %d")
    );
    assert_eq!(error_text(0x7f80_0000), Some("line %d error code missing"));
    assert_eq!(error_text(0x31), None); // 枚举域外
                                        // x=0 行文本（引擎原文拼写 'opn' 如实转录，不改写）。
    assert_eq!(
        COMPILE_ERROR_TABLE[47].text,
        "variable opn line %d cannot be declared constant"
    );
    // 引号原文如实：行[2] 含单引号、行[6] 含双引号、行[8] 尾空格。
    assert_eq!(COMPILE_ERROR_TABLE[2].text, "unexpected ';' on line %d");
    assert_eq!(
        COMPILE_ERROR_TABLE[6].text,
        "expected keyword \"takes\" on line %d"
    );
    assert_eq!(
        COMPILE_ERROR_TABLE[8].text,
        "expected type name on line %d "
    );
    // aux 域如实：行 21 y=1、哨兵行 y=0x42800000，其余全 0。
    for (i, e) in COMPILE_ERROR_TABLE.iter().enumerate() {
        let expect_aux = match i {
            21 => 1,
            48 => 0x4280_0000,
            _ => 0,
        };
        assert_eq!(e.aux, expect_aux, "aux mismatch at row {i}");
    }
    assert_eq!(FN_ERROR_TABLE_LOOKUP, 0x6f1e_03f0);
}
