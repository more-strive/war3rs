//! E-0105 证据检查：字体装载序产品化——真档哈希验收 + 装载序逐级对合。
//!
//! 期望值来源：docs/evidence/e0096.md + evidence/summaries/e0096-fontadjudicate.txt
//! （终裁：FRIZQT 无条件双槽回退/locale 旗标=字形开关/war3skins 映射行无消费者/
//! 名字→文件绑定缺位）、docs/evidence/e0077.md + evidence/summaries/e0077-font-chain.txt
//! （SIMPLEFONTSTRINGREGHASH/TSExplicitList<SIMPLEFONT> 注册表）、docs/evidence/e0040.md
//! 与 evidence/summaries/e0040-font-resources.txt（语料哈希锚：位缓冲勘误后的候选哈希，
//! E-0040 标注「独立读取验证 pending」——本测试经 mpq 产品面（E-0006/E-0007/E-0043 链，
//! explode 独立实现）对合即为该验证）。语料缺失 = 红不跳过；不造字体档。

use std::path::Path;

mod common;
use common::sha256;

use war3::font::{
    cache_key, creation_chain, fallback_slot_loads, locale_flag, war3skins_font_line_consumers,
    BindingOrigin, CreationStep, EngineInitStep, FallbackSlotLoad, LookupOutcome,
    SimpleFontRegistry, SimpleFontSlot, CACHE_KEY_CREATE_FN, CACHE_KEY_FORMAT,
    CONFIG_ONLY_FONT_KEYS, CONFIG_TXT_PATH, CSCREENFRAME_FONT_INIT_FN, CSCREENFRAME_REF_COUNT,
    CSCREENFRAME_UNKNOWN_ARG, DEFAULT_SCALE_TABLE, DEFAULT_SCALE_TABLE_ADDR, ENGINE_INIT_BODY_LEN,
    ENGINE_INIT_FN, ENGINE_INIT_STEPS, FDF_FONT_ATTR_VALUES, FDF_FONT_SCALES, FONT_CREATE_FN,
    FONT_NAME_BUF, FONT_TEXTURE_KEY, FONT_TEXTURE_READER_FN, FRIZQT_REF_SITES, FRIZQT_TTF,
    FRIZQT_TTF_VA, LANGID_FLAG_SET, LANGID_KEY, LANGID_SECTION, LOCALE_FLAG_ADDR,
    LOCALE_FLAG_GLYPH_READER_ADDRS, LOCALE_FLAG_WRITER_FN, MISC_SECTION, REGHASH_RELEASE_FN,
    SIMPLEFONTSTRINGREGHASH_SYM, SIMPLEFONTSTRINGREGHASH_SYM_VA, SIMPLEFONT_NODE_STRIDE,
    SKILL_REMAP_FN, SKINS_SECTION_DEFAULT, SKINS_SECTION_LOADER_FN, SKIN_MANAGER_CALLBACK_FN,
    SLOT_COUNT, SLOT_EFFECTIVE_SCALE, SLOT_INIT_FN, SLOT_LOAD_FN, SLOT_SCALE_FACTOR,
    SLOT_TABLE_ADDR, TSEXPLICITLIST_RESIZE_CALL_SITES, TSEXPLICITLIST_RESIZE_FN,
    TSEXPLICITLIST_SIMPLEFONT_SYM, TSEXPLICITLIST_SIMPLEFONT_SYM_VA, WAR3SKINS_CONSUMERS,
    WAR3SKINS_CONSUMER_COUNT, WAR3SKINS_DFST_PATH, WAR3SKINS_FONT_KEYS, WAR3SKINS_TXT_PATH,
    WAR3SKINS_TXT_VA,
};
use war3::mpq::{crypt::CryptTable, Archive};
use war3::uidref::{self, Presence};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 覆盖序（E-0003：War3.mpq → War3x.mpq → War3xLocal.mpq → War3Patch.mpq）。
const ARCHIVES: [&str; 4] = ["war3.mpq", "War3x.mpq", "War3xLocal.mpq", "War3Patch.mpq"];

/// `Fonts\dfst-m3u.ttf` 长度与 SHA-256（E-0040 位缓冲勘误后候选值；本测试对合即独立验证）。
const DFST_LEN: usize = 6_221_576;
const DFST_SHA256: &str = "da03874db48b05256fe961f56783f388bd37617eaf1791981fcfb3bbcd73aafb";
/// `Fonts\FRIZQT__.TTF` 长度与 SHA-256（同上，E-0040 勘误后候选值）。
const FRIZQT_LEN: usize = 62_316;
const FRIZQT_SHA256: &str = "8f798feb09a0e9dc97daf0a54b52a9a1a7b4cf7103fcb2aa1566ab36ac4dc41c";

/// war3skins.txt 三档在档记录（E-0040：归档, SHA-256；War3x.mpq 无此档）。
const WAR3SKINS_RECORDS: [(&str, &str); 3] = [
    (
        "war3.mpq",
        "f5d6a21259d178023172c0c3f1055cac4c01a39e26d2408b0317658c717e83e4",
    ),
    (
        "War3xLocal.mpq",
        "3c0d1e47e0f2bbb067b22c32614e7e11986f45ebe44e81aefe53db5367f5b5f5",
    ),
    (
        "War3Patch.mpq",
        "53cedda87d59c6d27ad2d30680d37faa410d37e9917c00b21d473cce9eed70c7",
    ),
];

fn archive_path(name: &str) -> std::path::PathBuf {
    Path::new(INSTALL).join(name)
}

fn sha_hex(bytes: &[u8]) -> String {
    sha256(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// 扫描 war3skins 文本中的字体映射行（E-0040 font_lines 形态 `Key=Fonts\dfst-m3u.ttf`）。
/// 返回（1 基行号, 键, 值）。
fn font_mapping_lines(text: &str) -> Vec<(usize, &str, &str)> {
    let mut out = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim_end_matches('\r');
        if let Some((k, v)) = line.split_once('=') {
            if WAR3SKINS_FONT_KEYS.contains(&k) {
                out.push((i + 1, k, v));
            }
        }
    }
    out
}

/// 真档哈希验收（E-0040 独立读取验证闭环）：war3.mpq 两字体档逐档长度/SHA-256/TTF 签名。
#[test]
fn fonts_extract_from_war3_mpq_with_recorded_hashes() {
    let crypt = CryptTable::new();
    let mut arch = Archive::open(&archive_path("war3.mpq")).expect("war3.mpq 打开失败");

    let dfst = arch
        .read_file(&crypt, b"Fonts\\dfst-m3u.ttf")
        .expect("dfst-m3u.ttf 抽取失败");
    assert_eq!(dfst.len(), DFST_LEN, "dfst-m3u.ttf 解出长度");
    assert_eq!(
        sha_hex(&dfst),
        DFST_SHA256,
        "dfst-m3u.ttf SHA-256 对合 E-0040"
    );
    assert_eq!(
        &dfst[..4],
        &[0x00, 0x01, 0x00, 0x00],
        "TTF 1.0 签名 00010000（E-0040）"
    );

    let frizqt = arch
        .read_file(&crypt, b"Fonts\\FRIZQT__.TTF")
        .expect("FRIZQT__.TTF 抽取失败");
    assert_eq!(frizqt.len(), FRIZQT_LEN, "FRIZQT__.TTF 解出长度");
    assert_eq!(
        sha_hex(&frizqt),
        FRIZQT_SHA256,
        "FRIZQT__.TTF SHA-256 对合 E-0040"
    );
    assert_eq!(
        &frizqt[..4],
        &[0x00, 0x01, 0x00, 0x00],
        "TTF 1.0 签名 00010000（E-0040）"
    );
}

/// 在档性镜像 E-0040：两字体档仅 war3.mpq 命中（四档覆盖序 + 按名 extract 试取复核
/// ——遵守「mpq list≠全貌」教训，不凭查找缺失断言缺席）。
#[test]
fn font_presence_and_negative_extract_match_e0040() {
    let crypt = CryptTable::new();
    let mut archives: Vec<Archive> = ARCHIVES
        .iter()
        .map(|n| Archive::open(&archive_path(n)).unwrap_or_else(|e| panic!("{n} 打开失败: {e}")))
        .collect();

    for name in [
        b"Fonts\\dfst-m3u.ttf".as_slice(),
        b"Fonts\\FRIZQT__.TTF".as_slice(),
    ] {
        assert_eq!(
            uidref::presence(&archives, &crypt, std::str::from_utf8(name).unwrap()),
            Presence::Exact { archive: 0 },
            "{:?} 应仅 war3.mpq 命中（E-0040）",
            String::from_utf8_lossy(name)
        );
        // 三覆盖档按名试取均未命中（E-0040 hash-lookup 未命中的 extract 复核）。
        for arch in archives.iter_mut().skip(1) {
            assert!(
                arch.read_file(&crypt, name).is_err(),
                "{:?} 不应在覆盖档命中（E-0040）",
                String::from_utf8_lossy(name)
            );
        }
    }
}

/// war3skins.txt 三档哈希 + 六映射行内容 + 映射行指向文件的真实在档性闭环。
#[test]
fn war3skins_font_mapping_lines_match_e0040() {
    let crypt = CryptTable::new();

    for (archive, sha) in WAR3SKINS_RECORDS {
        let mut arch = Archive::open(&archive_path(archive)).expect("归档打开失败");
        let data = arch
            .read_file(&crypt, WAR3SKINS_TXT_PATH.as_bytes())
            .unwrap_or_else(|e| panic!("{archive} 的 war3skins.txt 抽取失败: {e}"));
        assert_eq!(
            sha_hex(&data),
            sha,
            "{archive} war3skins.txt SHA-256 对合 E-0040"
        );

        let text = String::from_utf8_lossy(&data);
        let lines = font_mapping_lines(&text);
        assert_eq!(lines.len(), 6, "{archive} 字体映射行数（E-0040 六行）");
        for (pos, (lineno, key, value)) in lines.iter().enumerate() {
            assert_eq!(
                *key, WAR3SKINS_FONT_KEYS[pos],
                "{archive} 映射行序（E-0040 逐行序）"
            );
            assert_eq!(*value, WAR3SKINS_DFST_PATH, "{archive} {key} 映射值");
            // E-0040 行号锚：war3.mpq 首行 225，War3xLocal/War3Patch 首行 315。
            let first = if archive == "war3.mpq" { 225 } else { 315 };
            assert_eq!(*lineno, first + pos, "{archive} {key} 行号（E-0040）");
        }
    }

    // 映射行指向的文件真实在档且哈希对合（配置原值 → 档内文件闭环）。
    let mut arch = Archive::open(&archive_path("war3.mpq")).expect("war3.mpq 打开失败");
    let dfst = arch
        .read_file(&crypt, WAR3SKINS_DFST_PATH.as_bytes())
        .expect("映射行指向的 dfst-m3u.ttf 抽取失败");
    assert_eq!(sha_hex(&dfst), DFST_SHA256);
}

/// 装载序逐级对合（E-0096 终裁①②③）：locale 旗标 → FRIZQT 无条件双槽回退 →
/// 按名解析（注册表填充→查询）→ war3skins 映射行消费面恒空。
#[test]
fn loading_order_levels_match_e0096() {
    // 级 1（E-0096 C4）：locale 旗标集合逐点；旗标不切字体文件（终裁①）。
    assert!(locale_flag(0x804) && locale_flag(0x41e) && locale_flag(0x412));
    assert!(!locale_flag(0x409) && !locale_flag(0x000));

    // 级 2（E-0096 终裁①）：双槽回退无条件、与旗标两态逐字段相等。
    assert_eq!(fallback_slot_loads(false), fallback_slot_loads(true));
    let loads: [FallbackSlotLoad; SLOT_COUNT] = fallback_slot_loads(false);
    assert_eq!(loads.len(), 2);
    assert!(loads
        .iter()
        .all(|l| l.file == FRIZQT_TTF && l.unconditional));
    assert_eq!(loads[0].scale, DEFAULT_SCALE_TABLE[0] * SLOT_SCALE_FACTOR);
    assert_eq!(loads[0].scale, 0.012);

    // 级 3（E-0096 终裁③ + E-0077 ③）：空注册表（填充侧未定位）查名无绑定；
    // 唯一绑定入口=显式外部填充；TSExplicitList 槽按 0xC 三字组外部填充。
    let mut reg = SimpleFontRegistry::new();
    assert_eq!(reg.lookup("MasterFont"), LookupOutcome::Unbound);
    assert!(reg.bindings().is_empty());
    reg.bind_external("MasterFont", WAR3SKINS_DFST_PATH);
    reg.push_slot(SimpleFontSlot { words: [0; 3] });
    assert_eq!(reg.slot_count(), 1);
    match reg.lookup("MasterFont") {
        LookupOutcome::Bound { name, file } => {
            assert_eq!(name, "MasterFont");
            assert_eq!(file, WAR3SKINS_DFST_PATH);
        }
        other => panic!("外部填充后应命中: {other:?}"),
    }
    assert_eq!(reg.bindings()[0].origin, BindingOrigin::ExternalFill);
    assert_eq!(reg.lookup("EscMenuTextFont"), LookupOutcome::Unbound);

    // 级 4（E-0096 终裁②/C12；键式＝RENDER-EV-99 事实④：%d=旗标原值/%f=字号
    // ÷0.6f 钳 ≤1.0）：按名解析走缓存键 + 创建链（与注册表状态无关地可执行）。
    assert_eq!(cache_key("MasterFont", 0, 0.01), "MasterFont-0-0.016667");
    let chain = creation_chain("MasterFont", 0, 0.01);
    assert_eq!(chain.key, "MasterFont-0-0.016667");
    assert_eq!(chain.source, "MasterFont");
    assert_eq!(chain.scale.to_bits(), 0x3c88_8888, "0.01÷0.6 位型");
    assert_eq!(chain.create_flags, 0);
    assert_eq!(chain.steps[4], CreationStep::Create);
    assert_eq!(chain.steps.len(), 6);
    // 旗标只进 Create 实参登记（flag&3），不改变链步骤序（终裁①：旗标不切文件）。
    assert_eq!(creation_chain("MasterFont", 0b101, 0.01).steps, chain.steps);

    // 级 5（E-0096 终裁③/A1）：war3skins 映射行消费面恒空；消费方全量恰 2 均非字体行。
    assert!(war3skins_font_line_consumers().is_empty());
    assert_eq!(WAR3SKINS_CONSUMERS.len(), WAR3SKINS_CONSUMER_COUNT);
    assert_eq!(WAR3SKINS_CONSUMER_COUNT, 2);
}

/// 证据锚点全表对合：串 VA/函数 VA/常量表与 E-0096/E-0077/E-0040 登记值逐项相等。
#[test]
fn evidence_anchor_constants_match_registry() {
    // E-0096 事实②（FRIZQT 链汇编逐址）。
    assert_eq!(FRIZQT_TTF, "FRIZQT__.TTF");
    assert_eq!(FRIZQT_TTF_VA, 0x6f95_d410);
    assert_eq!(FRIZQT_REF_SITES, [0x6f0c_a25e, 0x6f17_5ebc]);
    assert_eq!(SLOT_INIT_FN, 0x6f17_5e20);
    assert_eq!(SLOT_LOAD_FN, 0x6f17_5f20);
    assert_eq!(SLOT_TABLE_ADDR, 0x6fbe_3b74);
    assert_eq!(DEFAULT_SCALE_TABLE_ADDR, 0x6f96_439c);
    assert_eq!(DEFAULT_SCALE_TABLE[0], 0.02);
    assert_eq!(DEFAULT_SCALE_TABLE[1], 0.02);
    assert!(DEFAULT_SCALE_TABLE[2].is_infinite());
    assert!((DEFAULT_SCALE_TABLE[3] - core::f32::consts::PI).abs() < 1e-6);
    assert_eq!(LANGID_FLAG_SET, [0x404, 0x411, 0x412, 0x41e, 0x804]);
    assert_eq!(LOCALE_FLAG_ADDR, 0x6fbb_d35c);
    assert_eq!(LOCALE_FLAG_WRITER_FN, 0x6f0d_a200);
    assert_eq!(
        LOCALE_FLAG_GLYPH_READER_ADDRS,
        [
            0x6f0d_77ae,
            0x6f0d_ad74,
            0x6f0d_b700,
            0x6f0d_b77c,
            0x6f0d_b812,
            0x6f0d_ba6d
        ]
    );
    assert_eq!(CACHE_KEY_FORMAT, "%s-%d-%f");
    assert_eq!(CACHE_KEY_CREATE_FN, 0x6f17_f870);
    assert_eq!(FONT_CREATE_FN, 0x6f0c_ebd0);
    assert_eq!(FONT_NAME_BUF, 0x104);
    // CScreenFrame 链（E-0077 事实④/E-0096 终裁①第二硬编码点）。
    assert_eq!(CSCREENFRAME_FONT_INIT_FN, 0x6f0c_a1d0);
    assert_eq!(CSCREENFRAME_REF_COUNT, 500);
    assert_eq!(CSCREENFRAME_UNKNOWN_ARG, 0x3c75_c28f);
    // E-0096 事实③④（引擎初始化 + war3skins 消费方普查）。
    assert_eq!(ENGINE_INIT_FN, 0x6f02_80e0);
    assert_eq!(ENGINE_INIT_BODY_LEN, 948);
    assert_eq!(WAR3SKINS_TXT_PATH, "UI\\war3skins.txt");
    assert_eq!(WAR3SKINS_TXT_VA, 0x6f95_1c70);
    assert_eq!(SKINS_SECTION_LOADER_FN, 0x6f32_a2b0);
    assert_eq!(SKIN_MANAGER_CALLBACK_FN, 0x6f32_2220);
    assert_eq!(SKINS_SECTION_DEFAULT, "Default");
    assert_eq!(SKILL_REMAP_FN, 0x6f6d_8a10);
    assert_eq!(MISC_SECTION, "Misc");
    assert_eq!(FONT_TEXTURE_KEY, "FontTexture");
    assert_eq!(FONT_TEXTURE_READER_FN, 0x6f02_a420);
    // E-0077 事实③（注册表具名锚）+ E-0096 未决③（填充侧缺位事实）。
    assert_eq!(
        SIMPLEFONTSTRINGREGHASH_SYM,
        "s___AUSIMPLEFONTSTRINGREGHASH___6fb7d938"
    );
    assert_eq!(SIMPLEFONTSTRINGREGHASH_SYM_VA, 0x6fb7_d938);
    assert_eq!(REGHASH_RELEASE_FN, 0x6f0c_5c50);
    assert_eq!(
        TSEXPLICITLIST_SIMPLEFONT_SYM,
        "s___AV__TSExplicitList_USIMPLEFONT_6fb7da18"
    );
    assert_eq!(TSEXPLICITLIST_SIMPLEFONT_SYM_VA, 0x6fb7_da18);
    assert_eq!(TSEXPLICITLIST_RESIZE_FN, 0x6f0c_8460);
    assert_eq!(TSEXPLICITLIST_RESIZE_CALL_SITES, [0x6f0c_88a9, 0x6f0c_8b5d]);
    assert_eq!(SIMPLEFONT_NODE_STRIDE, 0xC);
    // E-0040 语料侧（LANGID 来源勘误后的 config 三元组 + FDF 属性全集）。
    assert_eq!(CONFIG_TXT_PATH, "config.txt");
    assert_eq!(LANGID_KEY, "LANGID");
    assert_eq!(LANGID_SECTION, "Game");
    assert_eq!(
        FDF_FONT_ATTR_VALUES,
        ["MasterFont", "EscMenuTextFont", "InfoPanelTextFont"]
    );
    assert_eq!(FDF_FONT_SCALES.len(), 8);
    // E-0096 B3：缩放域=区间 0.008..0.024；回退链有效缩放 0.012 同域互证（区间内、
    // 非观测值集元素）。域界由运行期走查得出。
    let domain = (
        FDF_FONT_SCALES.iter().copied().fold(f32::MAX, f32::min),
        FDF_FONT_SCALES.iter().copied().fold(f32::MIN, f32::max),
    );
    assert!(SLOT_EFFECTIVE_SCALE > domain.0 && SLOT_EFFECTIVE_SCALE < domain.1);
    assert!(!FDF_FONT_SCALES.contains(&SLOT_EFFECTIVE_SCALE));
    assert_eq!(CONFIG_ONLY_FONT_KEYS, ["EscMenuTextFont"]);
    assert_eq!(WAR3SKINS_DFST_PATH, "Fonts\\dfst-m3u.ttf");
    // 装载序步骤表：war3skins 步与 FontTexture 步在列，尾段 SCREENCAP 标记在案。
    let skins: Option<&EngineInitStep> =
        ENGINE_INIT_STEPS.iter().find(|s| s.va == WAR3SKINS_TXT_VA);
    assert_eq!(skins.map(|s| s.target), Some(SKINS_SECTION_LOADER_FN));
    let texture = ENGINE_INIT_STEPS.iter().find(|s| s.va == 0x6f95_1c8c);
    assert_eq!(texture.map(|s| s.target), Some(FONT_TEXTURE_READER_FN));
    assert!(ENGINE_INIT_STEPS.iter().any(|s| s.screencap_tail));
}
