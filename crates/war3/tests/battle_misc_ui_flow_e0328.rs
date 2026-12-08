//! E-0328 非 AI 剩余六族 152/153 native 行为验收——位级向量与机械名表
//! （2026-12-03 M2-W 写码窗首发；同日续作窗对局线 R80 按真字节真值位级收紧）。
//!
//! 对拍源：
//! - `evidence/summaries/e0328-misc-ui-flow-emu.txt`（98/98 真字节）与
//!   `evidence/summaries/e0328-misc-ui-flow-static.txt`（69/69 静态），摘要 SHA-256
//!   双锚见 `world_runtime::misc_ui_flow::E0328_{STATIC,EMU}_SUMMARY_SHA256`；
//! - `evidence/summaries/e0328-supp1-sse-crt-emu.txt`（52/52 真字节，增补一：三处
//!   浮点调用点的算术通道＋CRT 转整体 32 位语义），摘要 SHA-256 锚
//!   `E0328_SUPP1_EMU_SUMMARY_SHA256`；
//! - 查库命中的在档真值：S2R 核 `0x6f053bf0` 十条（E-0250
//!   `e0250j-pathclose-asm.txt` 串表＋`e0250h-walk-emu.txt`、E-0247
//!   `"0.005"@0x6f9612c0`）；RNG 步进链（E-0322 `e0322-pre2-particles.txt` Q6）；
//! - E-0319 增补 JGAP-EV Q8（2026-12-07 消费窗）：`VersionSupported` 表
//!   `0x6fbb80e0` 初始化站 `FUN_6f029960`——`evidence/summaries/jgap-ev-static.txt`
//!   §Q8（写站 `0x6f029a37`／门序／阈值 `[1,2]`）＋
//!   `evidence/summaries/jgap-ev-emu.txt` E7（写值段直驱四向量＋写门 jae 毒化
//!   保持），摘要 SHA-256 锚 `JGAP_EV_{STATIC,EMU}_SUMMARY_SHA256`。
//!
//! 口径：能闭合的向量**位级相等**；不能闭合的以**偏差钉**锁住（同时钉真值与产品
//! 现值，增补落位后翻钉），不以容差带过。桥级行为见
//! `battle_misc_ui_flow_e0328_bridge`。

mod common;

use std::collections::BTreeSet;
use std::path::Path;

use war3::render::particle2::StormRng;
use war3::script_runtime::jass_rng::JassRng;
use war3::world_runtime::misc_ui_flow::{
    dialog_text, flow_save, math_str, selection, tech_upgrade, world_aux, E0328_EMU_SUMMARY_SHA256,
    E0328_NATIVES, E0328_STATIC_SUMMARY_SHA256, FAMILY_SHA1, TOTAL_COMMON_J_SHA1, TOTAL_FULL_SHA1,
};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

fn bit(v: f32) -> u32 {
    v.to_bits()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

// ===== 机械名表与摘要锚 =====

/// 摘要锚字节取 git blob（`git show HEAD:`）而非工作树副本：本机
/// `core.autocrlf=true` 时 pull 重检出的工作树副本会被 smudge 成 CRLF、
/// 哈希随之漂移（2026-12-03 实证：blob 与锚一致而工作树副本差）；
/// 共享文档口径＝「从 `git show HEAD:path` 出发」。
fn summary_blob(root: &Path, rel: &str) -> Vec<u8> {
    let out = std::process::Command::new("git")
        .current_dir(root)
        .args(["show", &format!("HEAD:{rel}")])
        .output()
        .unwrap_or_else(|e| panic!("{rel} git show 执行失败: {e}"));
    assert!(out.status.success(), "{rel} git show HEAD 失败");
    out.stdout
}

#[test]
fn summary_anchors_match_banked_files() {
    let root = Path::new(CORPUS).join("..").join("..");
    for (rel, expect) in [
        (
            "evidence/summaries/e0328-misc-ui-flow-static.txt",
            E0328_STATIC_SUMMARY_SHA256,
        ),
        (
            "evidence/summaries/e0328-misc-ui-flow-emu.txt",
            E0328_EMU_SUMMARY_SHA256,
        ),
        (
            "evidence/summaries/e0328-supp1-static-asm.txt",
            war3::world_runtime::misc_ui_flow::E0328_SUPP1_STATIC_SUMMARY_SHA256,
        ),
        (
            "evidence/summaries/e0328-supp1-sse-crt-emu.txt",
            war3::world_runtime::misc_ui_flow::E0328_SUPP1_EMU_SUMMARY_SHA256,
        ),
    ] {
        let bytes = summary_blob(&root, rel);
        assert_eq!(
            hex(&common::sha256(&bytes)),
            expect,
            "{rel} SHA-256 偏离登记锚"
        );
    }
}

/// 权威表 ↔ 静态摘要「153 名逐条入口 VA」逐条相等，且与共享 `native_table` 同址。
#[test]
fn native_table_matches_static_summary_lines() {
    let text = std::fs::read_to_string(
        Path::new(CORPUS)
            .join("..")
            .join("..")
            .join("evidence/summaries/e0328-misc-ui-flow-static.txt"),
    )
    .expect("静态摘要在仓");
    let mut in_table = false;
    let mut seen = BTreeSet::new();
    for line in text.lines() {
        if line.starts_with("### 153 名逐条入口 VA") {
            in_table = true;
            continue;
        }
        if !in_table {
            continue;
        }
        // 行形：`    <名> 0x<VA> <sig> ; <首指令>`；族标题与空行跳过。
        let body = line.trim_start();
        let mut parts = body.split_whitespace();
        let (Some(name), Some(va)) = (parts.next(), parts.next()) else {
            continue;
        };
        let Some(hexpart) = va.strip_prefix("0x") else {
            continue;
        };
        if hexpart.len() != 8 || !hexpart.bytes().all(|b| b.is_ascii_hexdigit()) {
            continue;
        }
        let va = u32::from_str_radix(hexpart, 16).unwrap();
        let spec = E0328_NATIVES
            .iter()
            .find(|s| s.name == name)
            .unwrap_or_else(|| panic!("{name} 不在权威表"));
        assert_eq!(spec.fn_va, va, "{name} 入口 VA 与静态摘要不一致");
        let entry = war3::jass::native(name).unwrap_or_else(|| panic!("{name} 不在 native_table"));
        assert_eq!(entry.fn_va, va, "{name} native_table VA");
        assert!(!entry.ai_only, "{name} 非 AI 块注册");
        assert!(seen.insert(name), "{name} 重复");
    }
    assert_eq!(seen.len(), 153, "静态摘要逐条表应 153 行");
}

/// 六族与合计的 `name|sig|0xVA` SHA-1 锚（静态摘要 §1 的钉值式复算）。
///
/// 排序键＝**名**（探针 `sorted(names)` 后拼行；不能按整行排——`Preload` 是
/// `PreloadEnd` 的前缀，分隔符 `|`(0x7c) 大于 `E`(0x45)，按行排会调换二者）。
#[test]
fn family_and_total_sha1_anchors() {
    let line_of = |spec: &war3::world_runtime::misc_ui_flow::E0328NativeSpec| {
        let entry = war3::jass::native(spec.name).unwrap();
        format!("{}|{}|0x{:08x}", spec.name, entry.sig, spec.fn_va)
    };
    for (family, expect) in FAMILY_SHA1 {
        let mut names: Vec<&str> = E0328_NATIVES
            .iter()
            .filter(|s| s.family == family)
            .map(|s| s.name)
            .collect();
        names.sort_unstable();
        let lines: Vec<String> = names
            .iter()
            .map(|n| line_of(E0328_NATIVES.iter().find(|s| s.name == *n).unwrap()))
            .collect();
        assert_eq!(
            hex(&war3::mapload::sha1(lines.join("\n").as_bytes())),
            expect,
            "{family}"
        );
    }
    let by_name = |s: &str| E0328_NATIVES.iter().find(|x| x.name == s).unwrap();
    let mut all: Vec<&str> = E0328_NATIVES.iter().map(|s| s.name).collect();
    all.sort_unstable();
    let all: Vec<String> = all.iter().map(|n| line_of(by_name(n))).collect();
    assert_eq!(
        hex(&war3::mapload::sha1(all.join("\n").as_bytes())),
        TOTAL_FULL_SHA1,
        "全表 153"
    );
    let mut common_j: Vec<&str> = E0328_NATIVES
        .iter()
        .filter(|s| !s.non_common_j)
        .map(|s| s.name)
        .collect();
    common_j.sort_unstable();
    let common_j: Vec<String> = common_j.iter().map(|n| line_of(by_name(n))).collect();
    assert_eq!(common_j.len(), 152);
    assert_eq!(
        hex(&war3::mapload::sha1(common_j.join("\n").as_bytes())),
        TOTAL_COMMON_J_SHA1,
        "common.j 152"
    );
}

/// 权威表形状（族名数、唯一非 common.j 名、零重名）。
#[test]
fn e0328_table_shape_invariants() {
    let names: BTreeSet<&str> = E0328_NATIVES.iter().map(|s| s.name).collect();
    assert_eq!(names.len(), E0328_NATIVES.len(), "零重名");
    assert_eq!(E0328_NATIVES.len(), 153);
    let count = |fam: &str| E0328_NATIVES.iter().filter(|s| s.family == fam).count();
    assert_eq!(count("选择"), 10);
    assert_eq!(count("对话/文本"), 14);
    assert_eq!(count("科技升级"), 4);
    assert_eq!(count("地图标志/作弊/预载"), 11);
    assert_eq!(count("对局流程/存读档"), 19);
    assert_eq!(count("其他（基础类型/句柄/杂项）"), 95);
    let non_common: Vec<&str> = E0328_NATIVES
        .iter()
        .filter(|s| s.non_common_j)
        .map(|s| s.name)
        .collect();
    assert_eq!(non_common, vec!["DialogSetAsync"]);
}

// ===== StringHash（SH-01..12、SH-EQ1..3） =====

#[test]
fn string_hash_storm_590_vectors() {
    // SH-01：Storm 核对 "" 返 0xbd49d10d（Game.dll native 壳对空串早退返 0）。
    assert_eq!(
        war3::storm::string_hash_storm_590(b""),
        0xbd49_d10d,
        "SH-01"
    );
    for (bytes, expect) in [
        (&b"a"[..], 0xa161_4b4du32),     // SH-02
        (b"A", 0xa161_4b4d),             // SH-03
        (b"a/b/c", 0xb8f6_e3d7),         // SH-04
        (b"A\\B\\C", 0xb8f6_e3d7),       // SH-05
        (b"hello world", 0xa2cb_5052),   // SH-06
        (b"abcdefghijkl", 0xea9c_4f7a),  // SH-07
        (b"abcdefghijklm", 0xc9a8_ad4d), // SH-08
        (
            b"Abilities\\Spells\\Human\\HolyBolt\\HolyBoltSpecialArt.mdl",
            0xba0c_c74e,
        ), // SH-09
        (b"\xc3\xa9_utf8", 0x190d_41c9), // SH-10
    ] {
        assert_eq!(
            war3::storm::string_hash_storm_590(bytes),
            expect,
            "Storm#590({bytes:?})"
        );
    }
    // SH-11/12＋SH-EQ3：1023 字节截断（`x`×1050 同 `x`×1023）。
    let x1023 = war3::storm::string_hash_storm_590(&[b'x'; 1023]);
    assert_eq!(x1023, 0xa166_5f91, "SH-11");
    assert_eq!(
        war3::storm::string_hash_storm_590(&[b'x'; 1050]),
        x1023,
        "SH-12"
    );
}

/// Game.dll `StringHash` native 壳：null/空串早退返 0；非空走 Storm!590。
#[test]
fn string_hash_native_shell() {
    assert_eq!(
        math_str::string_hash(""),
        0,
        "空串 native 面返 0（非 Storm 核值）"
    );
    assert_eq!(math_str::string_hash("a") as u32, 0xa161_4b4d);
    assert_eq!(
        math_str::string_hash("A") as u32,
        0xa161_4b4d,
        "SH-EQ1 大小写折叠"
    );
    assert_eq!(
        math_str::string_hash("a/b/c"),
        math_str::string_hash("A\\B\\C"),
        "SH-EQ2 斜杠折叠"
    );
}

// ===== 数学：位级闭合面（M-DEG1..4、M-RAD1..3、M-ACOS1..5、M-ATAN1..3、M-TAN1..2、
// M-POW1/2/3/5、M-I2R1..2、M-R2I1..4） =====

#[test]
fn math_bit_exact_vectors() {
    // 输入＝探针 `pf()` 的 f32 最近舍入（`math.pi`→0x40490fdb、`-pi/2`→0xbfc90fdb、
    // `pi/4`→0x3f490fdb）。
    for (id, x, expect) in [
        ("M-DEG1", 0.0f32, 0x0000_0000u32),
        ("M-DEG2", 90.0, 0x3fc9_0fda),
        ("M-DEG3", 180.0, 0x4049_0fda),
        ("M-DEG4", -45.0, 0xbf49_0fda),
    ] {
        assert_eq!(bit(math_str::deg2rad(x)), expect, "{id} Deg2Rad({x})");
    }
    for (id, x, expect) in [
        ("M-RAD1", 0.0f32, 0x0000_0000u32),
        ("M-RAD2", std::f32::consts::PI, 0x4334_0000),
        ("M-RAD3", -std::f32::consts::FRAC_PI_2, 0xc2b4_0000),
    ] {
        assert_eq!(bit(math_str::rad2deg(x)), expect, "{id} Rad2Deg({x})");
    }
    for (id, x, expect) in [
        ("M-ACOS1", -1.0f32, 0x4049_0fdbu32),
        ("M-ACOS2", 0.0, 0x3fc9_0fda),
        ("M-ACOS3", 0.5, 0x3f86_0a91),
        ("M-ACOS4", 1.0, 0x0000_0000),
        ("M-ACOS5", 1.5, 0x0000_0000),
    ] {
        assert_eq!(
            bit(math_str::acos(x)),
            expect,
            "{id} Acos({x})（越界→0.0f 非 NaN）"
        );
    }
    for (id, x, expect) in [
        ("M-ATAN1", 0.0f32, 0x0000_0000u32),
        ("M-ATAN2", 1.0, 0x3f49_0fdc),
        ("M-ATAN3", -1.0, 0xbf49_0fdc),
    ] {
        assert_eq!(bit(math_str::atan(x)), expect, "{id} Atan({x})");
    }
    assert_eq!(bit(math_str::tan(0.0)), 0, "M-TAN1");
    assert_eq!(
        bit(math_str::tan(std::f32::consts::FRAC_PI_4)),
        0x3f80_0000,
        "M-TAN2"
    );
    for (id, x, y, expect) in [
        ("M-POW1", 2.0f32, 10.0f32, 0x4480_0000u32),
        ("M-POW2", 2.0, 0.0, 0x3f80_0000),
        ("M-POW3", 0.0, -1.0, 0x0000_0000),
        ("M-POW5", -2.0, 3.0, 0xc100_0000),
    ] {
        assert_eq!(bit(math_str::pow(x, y)), expect, "{id} Pow({x},{y})");
    }
    assert_eq!(bit(math_str::i2r(0)), 0, "M-I2R1");
    assert_eq!(bit(math_str::i2r(-123456)), 0xc7f1_2000, "M-I2R2");
    assert_eq!(math_str::r2i(3.9), 3, "M-R2I1");
    assert_eq!(math_str::r2i(-3.9), -3, "M-R2I2");
    assert_eq!(math_str::r2i(1e20), i32::MAX, "M-R2I3");
    assert_eq!(math_str::r2i(-1e20), i32::MIN, "M-R2I4");
}

/// `Asin` 偏差钉（U-M13）：`M-ASIN1/4/5` 位级一致；`Asin(0)`、`Asin(0.5)` 与真值
/// 不符——核体下标变换未转写，产品取 `π/2 − acos`。
#[test]
fn asin_deviation_pins() {
    assert_eq!(bit(math_str::asin(-1.0)), 0xbfc9_0fdb, "M-ASIN1 位级一致");
    assert_eq!(bit(math_str::asin(1.0)), 0x3fc9_0fdb, "M-ASIN4 位级一致");
    assert_eq!(bit(math_str::asin(-2.0)), 0, "M-ASIN5 越界→0.0f");
    assert_eq!(
        (bit(math_str::asin(0.0)), 0x0000_0000u32),
        (0x3400_0000, 0x0000_0000),
        "M-ASIN2 偏差钉：产品 0x34000000 ≠ 真值 0"
    );
    assert_eq!(
        (bit(math_str::asin(0.5)), 0x3f06_0a91u32),
        (0x3f06_0a94, 0x3f06_0a91),
        "M-ASIN3 偏差钉：产品 0x3f060a94 ≠ 真值 0x3f060a91"
    );
}

/// `Pow` 偏差钉（U-M14）：`M-POW4 Pow(9,0.5)` 真值 `0x403ffffc`，产品 `0x40400000`。
#[test]
fn pow_deviation_pin() {
    assert_eq!(
        (bit(math_str::pow(9.0, 0.5)), 0x403f_fffcu32),
        (0x4040_0000, 0x403f_fffc),
        "M-POW4 偏差钉"
    );
}

// ===== R2SW（R2SW-1..11）、S2R（S2R-1..6＋在档十条）、SubString（SUB-1..7） =====

#[test]
fn r2sw_vectors_exact() {
    for (id, v, w, p, expect) in [
        ("R2SW-1", 1.5f32, 0, 3, "1.500"),
        ("R2SW-2", -0.25, 0, 3, "-0.250"),
        ("R2SW-3", 1.234567, 0, -1, "1.234567"),
        ("R2SW-4", 2.5, 0, -1, "2.5"),
        ("R2SW-5", 3.0, 0, -1, "3.0"),
        ("R2SW-6", 1.9999, 0, 2, "2.00"),
        ("R2SW-7", 1.5, 6, 2, "   1.50"),
        ("R2SW-8", f32::INFINITY, 0, 3, "inf"),
        ("R2SW-9", f32::NEG_INFINITY, 0, 3, "-inf"),
        ("R2SW-10", f32::MAX, 0, 3, "inf"),
        // R2SW-11：2^31 经软除 /10 一次得 214748384（0x4d4cccce），补一零。
        (
            "R2SW-11",
            f32::from_bits(0x4f00_0000),
            0,
            3,
            "2147483840.000",
        ),
    ] {
        assert_eq!(math_str::r2sw(v, w, p), expect, "{id} R2SW({v},{w},{p})");
    }
    assert_eq!(math_str::r2s(1.5), "1.500", "R2S＝R2SW(x,0,3)");
    assert_eq!(math_str::r2sw(-0.0, 0, 3), "0.000", "-0.0f 不写负号");
}

#[test]
fn s2r_vectors_bit_exact() {
    // 位型取自摘要 `%.6f` 打印的唯一 f32（探针数值容差判定，位值由此唯一确定）。
    for (id, s, expect) in [
        ("S2R-1", "123.456", 0x42f6_e979u32), // 123.456001
        ("S2R-2", "-0.125", 0xbe00_0000),     // -0.125000
        ("S2R-3", " 12.3", 0x0000_0000),      // 不跳前导空白
        ("S2R-4", "12.5;99", 0x4148_0001),    // 12.500001
        ("S2R-5", "1234567899", 0x4e93_2c05), // 1234567808
        ("S2R-6", "abc", 0x0000_0000),
    ] {
        assert_eq!(bit(math_str::s2r(s)), expect, "{id} S2R({s:?})");
    }
    // 查库在档真值（同核 `0x6f053bf0`）——E-0250 运动带 CRT 常量、E-0247 `"0.005"`。
    for (s, expect) in [
        ("0.95", 0x3f73_3334u32),
        ("0.33", 0x3ea8_f5c3),
        ("5.5", 0x40b0_0001),
        ("2.5", 0x4020_0000),
        ("0.005", 0x3ba3_d70a),
        ("-128000", 0xc7fa_0000),
        ("256", 0x4380_0000),
        ("4", 0x4080_0000),
        ("2", 0x4000_0000),
        ("1", 0x3f80_0000),
    ] {
        assert_eq!(bit(math_str::s2r(s)), expect, "在档 S2R({s:?})");
    }
}

#[test]
fn substring_vectors() {
    for (id, start, end, expect) in [
        ("SUB-1", 1, 4, "bcd"),
        ("SUB-2", 0, 6, "abcdef"),
        ("SUB-3", 3, 99, "def"),
        ("SUB-4", 4, 2, "ef"), // end<start<=len：NUL 哨兵在起点之前→读到串尾
        ("SUB-5", 3, 3, ""),
        ("SUB-6", 10, 12, ""),
        ("SUB-7", 0, 65538, "ab"), // i16 截断 65538→2
    ] {
        assert_eq!(math_str::substring("abcdef", start, end), expect, "{id}");
    }
    assert_eq!(
        math_str::substring("abcdef", -1, 3),
        "",
        "U-M6 安全门（原版越界前读）"
    );
}

// ===== SetRandomSeed（RNG-1..3 init 打包＋调后状态）与 RNG 核（E-0253 增补二换核后正向） =====

/// `init(seed)` 打包（RNG-1..3）与 `SetRandomSeed` 调后 JASS 流状态——调后＝
/// `init(seed)` 步进一次，首抽另用、不进 `GetRandom*` 序列（E-0253 增补二·5；
/// 调后五向量＝`e0328-um18-rng-emu.txt` 执行 E7）。
#[test]
fn set_random_seed_state_vectors() {
    for (id, seed, exp_s1) in [
        ("RNG-1", 0i32, 0x0000_0000u32),
        ("RNG-2", 12345, 0x7cc4_385c),
        ("RNG-3", 0x7fff_ffff, 0x5050_d8e8),
    ] {
        let init = JassRng::from_seed(seed as u32);
        assert_eq!(
            (init.value(), init.index_word()),
            (seed, exp_s1),
            "{id} init({seed})"
        );
    }
    for (seed, value, index_word) in [
        (0i32, 0x16be_8aa9u32, 0xb8c8_d4d8u32),
        (12345, 0xa04d_0406, 0x78b8_2040),
        (0x1234_5678, 0x28ea_c7b8, 0x7868_4868),
        (0x6970_7365, 0x1c46_318e, 0xa434_30f0),
        (-1, 0x6c19_b47a, 0xa098_b0c4),
    ] {
        assert_eq!(
            math_str::set_random_seed(seed),
            (value as i32, index_word),
            "SetRandomSeed({seed})"
        );
    }
}

/// `RNG-*` 首抽 `step0` 与 E-0322 Q6 四步链对真字节：E-0322 的 61 词表＋字节
/// 单位模数模型（[`StormRng`]）与产品 JASS 流 [`JassRng`] 换核后同一实现
/// （E-0253 增补二·1：字节偏移读法＝真核）。原 U-M18 偏差钉翻正向。
#[test]
fn rng_step0_true_bytes_storm_rng_and_jass_stream() {
    // (种子, init 序列第 1 步, 第 2 步)——执行 E2 向量行。
    for (seed, step0, step1) in [
        (0u32, 0x16be_8aa9u32, 0xba39_c860u32),
        (12345, 0xa04d_0406, 0x3098_dc7d),
        (0x7fff_ffff, 0x7736_e4c0, 0xd986_5b23),
    ] {
        assert_eq!(
            StormRng::new(seed).next_u32(),
            step0,
            "Seed({seed:#x}) step0 真字节"
        );
        assert_eq!(JassRng::from_seed(seed).next() as u32, step0, "JASS 流同核");
        // SetRandomSeed 调后：流值已是首抽 step0（另用，不进 GetRandom* 序列），
        // 下一次抽样取 init 序列第 2 步。
        let (v, iw) = math_str::set_random_seed(seed as i32);
        assert_eq!(v as u32, step0, "调后流值＝首抽");
        assert_eq!(
            JassRng::new(v, iw).next() as u32,
            step1,
            "调后下一次抽样用第 2 步"
        );
    }
    let mut rng = StormRng::new(0x1234_5678);
    assert_eq!(rng.idx_packed, 0x7c74_6084, "E-0322 Q6 init_idx");
    let out: [u32; 4] = core::array::from_fn(|_| rng.next_u32());
    assert_eq!(
        out,
        [0x28ea_c7b8, 0xccbc_2deb, 0x2889_ad69, 0x0e71_8081],
        "E-0322 Q6 四步链"
    );
}

// ===== 选择（SEL-1..4） =====

#[test]
fn selection_state_vectors() {
    let mut s = selection::SelectionState::default();
    // SEL-1：EnableDragSelect(1,0)→(1,0)；(0,1)→(0,1) 且取消框选。
    s.enable_drag_select(1, 0);
    assert_eq!(
        (s.toggles.drag_state, s.toggles.drag_ui, s.drag_cancel_count),
        (1, 0, 0)
    );
    s.enable_drag_select(0, 1);
    assert_eq!(
        (s.toggles.drag_state, s.toggles.drag_ui, s.drag_cancel_count),
        (0, 1, 1)
    );
    // SEL-2：EnablePreSelect(1,0)→(1,0) 且清预选高亮。
    s.enable_pre_select(1, 0);
    assert_eq!(
        (s.toggles.pre_state, s.toggles.pre_ui, s.pre_clear_count),
        (1, 0, 1)
    );
    // SEL-3：EnableSelect(1,1)→[+0x2a0/+0x2a4]=(1,1)。
    s.enable_select(0, 1, 1);
    assert_eq!((s.toggles.sel_state, s.toggles.sel_ui), (1, 1));
    // SEL-4：GetPlayerSelectable bit 6；null→0。
    assert!(selection::SelectionState::player_selectable(
        Some(0),
        Some(0x40)
    ));
    assert!(!selection::SelectionState::player_selectable(
        Some(0),
        Some(0)
    ));
    assert!(!selection::SelectionState::player_selectable(
        None,
        Some(0x40)
    ));
}

#[test]
fn selection_hard_cap_and_alive_gate() {
    let mut t = selection::SelectionState::default();
    for u in 0..12 {
        assert!(t.select_unit(0, 1000 + u, true, true, true), "前 12 名入表");
    }
    assert!(
        !t.select_unit(0, 2000, true, true, true),
        "12 上限：第 13 名拒"
    );
    assert_eq!(t.selected_units(0).len(), 12);
    assert!(!t.select_unit(0, 1000, true, true, true), "已在表→拒");
    // 存活门不过＝整体不动（不落定）。
    let before = t.synced[&0].realize_calls;
    assert!(!t.select_unit(0, 3000, true, false, true));
    assert_eq!(t.synced[&0].realize_calls, before, "存活门不过不 Realize");
    // 不可选旗：过存活门→仍 Realize＋刷新但不入表。
    let (r0, f0) = (t.synced[&0].realize_calls, t.synced[&0].refresh_calls);
    assert!(!t.select_unit(0, 3000, true, true, false));
    assert_eq!(
        (t.synced[&0].realize_calls, t.synced[&0].refresh_calls),
        (r0 + 1, f0 + 1)
    );
    assert!(!t.selected_units(0).contains(&3000));
    // 减选两支末尾均落定。
    assert!(t.select_unit(0, 1005, false, true, false));
    assert!(!t.selected_units(0).contains(&1005));
    assert_eq!(t.synced[&0].realize_calls, r0 + 2);
}

// ===== 对话/文本与电影滤镜（DLG-1、CF-1..4） =====

#[test]
fn dialog_ext_vectors() {
    let mut d = dialog_text::DialogExtState::default();
    // DLG-1：DialogSetAsync 写 [dialog+0x34]=1。
    d.set_async(0x3000_0001);
    assert!(d.dialogs[&0x3000_0001].async_flag);
    // 双事件码门 0x8025a/0x8025c（关联函数：不读自状态）。
    assert_eq!(
        dialog_text::DialogExtState::get_clicked_dialog(Some(0x8025a), Some(7)),
        7
    );
    assert_eq!(
        dialog_text::DialogExtState::get_clicked_dialog(Some(0x8025b), Some(9)),
        0,
        "非双码门"
    );
    assert_eq!(
        dialog_text::DialogExtState::get_clicked_dialog(None, Some(9)),
        0
    );
    assert_eq!(
        dialog_text::DialogExtState::get_clicked_button(Some(0x8025c), Some(11)),
        11
    );
    assert_eq!(
        dialog_text::DialogExtState::get_clicked_button(Some(0x8025a), None),
        0,
        "字段缺→0"
    );
    // DialogDestroy＝延迟销毁请求（E-0292）：命中置旗、不除名、重复静默；miss 不建项。
    assert!(d.destroy(true, 0x3000_0001));
    assert!(d.dialogs[&0x3000_0001].destroy_requested);
    assert!(d.destroy(true, 0x3000_0001));
    assert!(!d.destroy(false, 0x99));
    assert!(!d.dialogs.contains_key(&0x99));
    // DisplayTextToPlayer 自动时长＝SSE 链（E-0328 增补一 TXT-01..13 真字节）；
    // len=2/7/14 三处与截断式软浮点差 1 ulp（M2-W 首版即错在此）。
    for (n, want) in [
        (0usize, 0x4040_0000u32),
        (1, 0x4046_6666),
        (2, 0x404c_cccd),
        (5, 0x4060_0000),
        (7, 0x406c_cccd),
        (14, 0x408c_cccd),
        (15, 0x4090_0000),
        (100, 0x4150_0000),
        (255, 0x41e4_0000),
        (1000, 0x42ce_0000),
        (10000, 0x447a_c000),
        (100000, 0x461c_4c00),
        ((1 << 24) + 1, 0x49cc_cce5),
    ] {
        assert_eq!(bit(dialog_text::auto_text_duration(n)), want, "TXT len={n}");
    }
}

/// `PreloadEnd(timeout)`：`mulss 1000.0f` → `0x6f7712e0`（E-0328 增补一 PRE-01..11）。
#[test]
fn preload_end_sse_vectors() {
    let mut p = flow_save::PreloadState::default();
    for (t, want) in [
        (0.0f32, 0u32),
        (1.0, 1000),
        (12.5, 12500),
        (2.5, 2500),
        (0.029, 29),
        (0.001, 1),
        (1.0e6, 0x3b9a_ca00),
        (-1.0, 0xffff_fc18),
        (2147483.75, 0x8000_0000),
        (0.0005, 0),
        (3.3, 3300),
    ] {
        p.preload_end(t);
        assert_eq!(p.timeout_ms.unwrap() as u32, want, "PRE timeout={t}");
    }
    // 判别：截断式软浮点乘在 0.029f / 3.3f 处各少 1（M2-W 首版即错在此）。
    assert_eq!(
        math_str::r2i(war3::world_runtime::softfloat::soft_mul(0.029, 1000.0)),
        28
    );
    assert_eq!(
        math_str::r2i(war3::world_runtime::softfloat::soft_mul(3.3, 1000.0)),
        3299
    );
}

/// CRT 浮点转整 `0x6f7712e0` 的 32 位落盘语义（E-0328 增补一 FTOUI-01..17：界内截断、
/// 越界取低 32 位回绕、inf/NaN→0）。
#[test]
fn crt_float_to_u32_bits_vectors() {
    use flow_save::crt_float_to_u32_bits as f;
    assert_eq!(f(0.0), 0);
    assert_eq!(f(-0.0), 0);
    assert_eq!(f(0.5), 0);
    assert_eq!(f(-0.5), 0);
    assert_eq!(f(f32::from_bits(0x3f7f_f972)), 0);
    assert_eq!(f(12.5), 12);
    assert_eq!(f(-3.9), 0xffff_fffd);
    assert_eq!(f(f32::from_bits(0x41e7_ffff)), 28);
    assert_eq!(f(2147483520.0), 0x7fff_ff80);
    assert_eq!(f(2147483648.0), 0x8000_0000);
    assert_eq!(f(-2147483648.0), 0x8000_0000);
    assert_eq!(f(f32::from_bits(0xcf00_0001)), 0x7fff_ff00);
    assert_eq!(f(1.0e10), 0x540b_e400);
    assert_eq!(f(-1.0e10), 0xabf4_1c00);
    assert_eq!(f(f32::INFINITY), 0);
    assert_eq!(f(f32::NEG_INFINITY), 0);
    assert_eq!(f(f32::NAN), 0);
}

/// `CreateCorpse` 朝向＝软浮点乘 `FUN_6f0527e0`（E-0328 增补一 CORPSE-01..11；
/// IEEE 就近在 90°/270°/7° 处各差 1 ulp——此调用点确走软浮点通道）。
#[test]
fn create_corpse_facing_vectors() {
    for (deg, want) in [
        (0.0f32, 0x0000_0000u32),
        (90.0, 0x3fc9_0fda),
        (180.0, 0x4049_0fda),
        (270.0, 0x4096_cbe3),
        (45.0, 0x3f49_0fda),
        (360.0, 0x40c9_0fda),
        (359.9, 0x40c9_018e),
        (123.456, 0x4009_e6d4),
        (-90.0, 0xbfc9_0fda),
        (1.5, 0x3cd6_774f),
        (7.0, 0x3dfa_35dc),
    ] {
        assert_eq!(
            world_aux::corpse_facing_rad(deg).to_bits(),
            want,
            "CORPSE face={deg}"
        );
    }
    assert_eq!((90.0f32 * world_aux::DEG2RAD_CORPSE).to_bits(), 0x3fc9_0fdb);
    assert_eq!(
        (270.0f32 * world_aux::DEG2RAD_CORPSE).to_bits(),
        0x4096_cbe4
    );
    assert_eq!((7.0f32 * world_aux::DEG2RAD_CORPSE).to_bits(), 0x3dfa_35dd);
}

#[test]
fn cine_filter_vectors() {
    // CF-1：SetCineFilterBlendMode(0..5,6,99) → forwarded [0,1,2,3,4,5]。
    let forwarded: Vec<u32> = (0..8).filter_map(dialog_text::cine_blend_mode).collect();
    assert_eq!(forwarded, vec![0, 1, 2, 3, 4, 5]);
    assert_eq!(dialog_text::cine_blend_mode(99), None);
    // CF-2：TexMapFlags 位变换 0→1, 1→5, 2→1, 3→5, 4→忽略。
    assert_eq!(dialog_text::cine_tex_map_flags(0), Some(1));
    assert_eq!(dialog_text::cine_tex_map_flags(1), Some(5));
    assert_eq!(dialog_text::cine_tex_map_flags(2), Some(1));
    assert_eq!(dialog_text::cine_tex_map_flags(3), Some(5));
    assert_eq!(dialog_text::cine_tex_map_flags(4), None);
    let mut c = dialog_text::CineFilterState::default();
    // 初值只有 NDC 四角在档；其余字段未写前未知（不造缺省）。
    assert_eq!(c.ndc[2], 0.01);
    assert_eq!(
        (c.tex_map_flags, c.blend_mode, c.start_uv, c.start_color),
        (None, None, None, None)
    );
    assert!(!c.set_tex_map_flags(4), ">=4 静默忽略");
    assert_eq!(c.tex_map_flags, None);
    assert!(c.set_tex_map_flags(1));
    assert_eq!(c.tex_map_flags, Some(5));
    assert!(!c.set_blend_mode(6));
    assert_eq!(c.blend_mode, None);
    // CF-3：duration/displayed。
    c.set_duration(4.5);
    assert_eq!(c.duration, 4.5);
    c.set_displayed(false);
    assert!(!c.displayed);
    c.set_displayed(true);
    assert!(c.displayed);
    // UV min/max 排序；颜色实参序 (red,green,blue,alpha) 打包 A<<24|R<<16|G<<8|B。
    c.set_start_uv(0.8, 0.2, 0.1, 0.9);
    assert_eq!(c.start_uv, Some([0.1, 0.2, 0.8, 0.9]));
    c.set_start_color(0xff, 0x11, 0x22, 0x33);
    assert_eq!(c.start_color, Some(0xff11_2233));
    // CF-4：EnableUserUI / ForceCinematicSubtitles。
    let mut ui = dialog_text::CinematicUiState::default();
    ui.enable_user_ui(true);
    ui.force_cinematic_subtitles(true);
    assert_eq!((ui.user_ui, ui.force_subtitles), (1, 1));
    assert_eq!(bit(dialog_text::TEXT_DURATION_PER_CHAR), 0x3dcc_cccd);
    assert_eq!(bit(dialog_text::TEXT_DURATION_BASE), 0x4040_0000);
}

// ===== Waygate（WG-1、WG-XY1..3）与 IsSuspendedXP（XP-1） =====

#[test]
fn waygate_vectors() {
    let mut t = world_aux::WaygateTable::default();
    // WG-1：bit0 置/清。
    assert!(t.set_active(3, true));
    assert!(t.is_active(3));
    assert!(t.set_active(3, false));
    assert!(!t.is_active(3));
    // 槽合法域 1..=255。
    assert!(world_aux::WaygateTable::slot_ok(1) && world_aux::WaygateTable::slot_ok(255));
    assert!(!world_aux::WaygateTable::slot_ok(0) && !world_aux::WaygateTable::slot_ok(256));
    assert!(!t.set_active(0, true) && !t.set_active(256, true));
    assert_eq!(t.destination(0), None, "非法槽无读");
    // WG-XY1..3：floor 存 / +0.5f 格中心读回。
    for (ix, iy, ex, ey) in [(10.9f32, 20.1f32, 10.5f32, 20.5f32), (5.5, 7.99, 5.5, 7.5)] {
        assert!(t.set_destination(2, ix.floor() as i32, iy.floor() as i32));
        assert_eq!(t.destination(2), Some((ex, ey)), "WaygateDest({ix},{iy})");
    }
    assert_eq!(t.destination(7), Some((0.5, 0.5)), "WG-XY2 未写槽读零值");
}

#[test]
fn is_suspended_xp_four_states() {
    use world_aux::{is_suspended_xp, UNIT_FLAG_ILLUSION};
    // XP-1：null→1、非英雄→1、幻象→1、真英雄→下钻值。
    assert!(is_suspended_xp(false, None, 0, false), "null→1");
    assert!(is_suspended_xp(true, Some(b'h'), 0, false), "hfoo 非英雄→1");
    assert!(
        is_suspended_xp(true, Some(b'H'), UNIT_FLAG_ILLUSION, false),
        "Hpal 幻象→1"
    );
    assert!(
        !is_suspended_xp(true, Some(b'H'), 0, false),
        "真英雄未挂起→0"
    );
    assert!(is_suspended_xp(true, Some(b'H'), 0, true), "真英雄挂起→1");
}

// ===== 科技（TECH-1/2）、版本（VER-C00..11、VER-S1）、地图标志（MAPF-1）、战役（CAMP-1） =====

#[test]
fn tech_vectors() {
    // TECH-1：K-6 无符号 cmovb 钳位 (-5,0,42,100,150) → [100,0,42,100,100]。
    let got: Vec<i32> = [-5, 0, 42, 100, 150]
        .into_iter()
        .map(tech_upgrade::clamp_upgrade_progress)
        .collect();
    assert_eq!(got, vec![100, 0, 42, 100, 100]);
    // TECH-2：flags spec=0x10, all=0x18。
    assert_eq!(tech_upgrade::tech_count_flags(true), 0x10);
    assert_eq!(tech_upgrade::tech_count_flags(false), 0x18);
    let mut levels = tech_upgrade::TechLevelTable::new();
    let mut t = tech_upgrade::TechResearchedState::default();
    assert_eq!(t.add_researched(&mut levels, 0, 0x5268_6d65, 2), 2);
    assert_eq!(levels[&(0, 0x5268_6d65)], 2);
    // Set 单调递增（delta<=0 不动）。
    assert_eq!(t.set_researched(&mut levels, 2, 0, 0x5268_6d65, 1), 0);
    assert_eq!(levels[&(0, 0x5268_6d65)], 2, "不支持降级");
    assert_eq!(t.set_researched(&mut levels, 2, 0, 0x5268_6d65, 5), 3);
    assert_eq!(levels[&(0, 0x5268_6d65)], 5);
    // 上限（宿主供给的 max_levels）：未满判定。
    t.max_levels.insert(0x5268_6d66, 1);
    assert_eq!(t.add_researched(&mut levels, 0, 0x5268_6d66, 3), 1);
}

#[test]
fn version_vectors() {
    // VER-C00..11：2×2 矩阵 [[1,0],[1,1]]（行=当前版本 0/非 0）。
    assert_eq!(flow_save::VERSION_COMPAT_MATRIX, [[1, 0], [1, 1]]);
    for (id, cur, ver, expect) in [
        ("VER-C00", 0, 0, true),
        ("VER-C01", 0, 1, false),
        ("VER-C10", 1, 0, true),
        ("VER-C11", 1, 1, true),
    ] {
        assert_eq!(
            flow_save::version_compatible(cur, ver),
            Some(expect),
            "{id}"
        );
    }
    assert_eq!(
        flow_save::version_compatible(-1, 1),
        Some(true),
        "-1 哨兵同走非 RoC 支"
    );
    assert_eq!(flow_save::version_compatible(0, 2), None, "域外不猜");
    // VER-S1：表写 1,1 → (1,1)；表值由宿主注入。
    assert_eq!(flow_save::version_supported([1, 1], 0), Some(true));
    assert_eq!(flow_save::version_supported([1, 1], 1), Some(true));
    assert_eq!(flow_save::version_supported([1, 0], 1), Some(false));
    assert_eq!(flow_save::version_supported([1, 1], 2), None);
    assert_eq!(flow_save::VERSION_SUPPORTED_TABLE_VA, 0x6fbb_80e0);
}

/// `VersionSupported` 表址 `0x6fbb80e0` 落 `Game.dll` `.data` 的**原始数据之外**
/// （加载为零的未初始化尾段）——盘面无表内容，值只能由运行期写方/宿主供给。
#[test]
fn version_supported_table_is_beyond_raw_data() {
    let dll = std::fs::read(Path::new(CORPUS).join("Game.dll")).expect("Game.dll");
    let rd = |off: usize| u32::from_le_bytes(dll[off..off + 4].try_into().unwrap());
    let pe = rd(0x3c) as usize;
    let nsec = u16::from_le_bytes(dll[pe + 6..pe + 8].try_into().unwrap()) as usize;
    let opt = u16::from_le_bytes(dll[pe + 20..pe + 22].try_into().unwrap()) as usize;
    let rva = flow_save::VERSION_SUPPORTED_TABLE_VA - 0x6f00_0000;
    let mut hit = None;
    for k in 0..nsec {
        let e = pe + 24 + opt + k * 40;
        let (vsize, vaddr, rawsize) = (rd(e + 8), rd(e + 12), rd(e + 16));
        if vaddr <= rva && rva < vaddr + vsize {
            hit = Some((
                String::from_utf8_lossy(&dll[e..e + 8]).into_owned(),
                rva - vaddr,
                rawsize,
            ));
        }
    }
    let (name, delta, rawsize) = hit.expect("表址应落在某节内");
    assert!(name.starts_with(".data"), "节={name}");
    assert!(
        delta >= rawsize,
        "delta={delta:#x} rawsize={rawsize:#x}——应在原始数据之外"
    );
}

// ===== E-0319 增补 JGAP-EV Q8：VersionSupported 表初始化站 FUN_6f029960 =====

/// 摘要 blob 正身 SHA-256（LF；`git show HEAD:` 直读——工作树 autocrlf 检出形
/// 勿直读哈希，同 `summary_blob` 口径）。登记值见 `docs/evidence/e0319.md`
/// 增补（JGAP-EV）节与本窗任务记录。
const JGAP_EV_STATIC_SUMMARY_SHA256: &str =
    "73eda1d1a9799fa5b0e411bfe6401a29635a258ac07ce0aaf4224a2a956e0439";
const JGAP_EV_EMU_SUMMARY_SHA256: &str =
    "3a791cfea8dbc1d526f28b8a99135da392604fdb776653510d5f858e8c07b5e2";

/// 两门全过的门输入（「满足已证初始化条件」的会话注入面；E7 写值段直驱＝
/// 绕 Storm 依赖壳的算术验证口径）。
const GATES_PROVEN: flow_save::VersionSupportedSlotGates = flow_save::VersionSupportedSlotGates {
    record_hit: true,
    version_string_match: true,
};

/// JGAP-EV Q8 初始化站向量：写值段算术四向量（E7 直驱）＋单门跳写＋零表起步
/// （RoC `[0,0]`／TFT `[1,0]`）＋完整写门毒化保持＋读侧域外（`-1`、`2`）。
///
/// 口径：钉值机械引用（E7 报值逐条抄录）＋门序逐句转录（`jgap-ev-static.txt`
/// §Q8 行 1121–1213）；模型来源＝`probe_jgap_ev_{static,emu}.py`（零桥
/// capstone＋uc_emu32 直驱，非 REA job）；消费窗零 REA job、零 War3.exe。
#[test]
fn version_supported_init_station_vectors() {
    let root = Path::new(CORPUS).join("..").join("..");
    // 摘要 blob 双锚。
    for (rel, expect) in [
        (
            "evidence/summaries/jgap-ev-static.txt",
            JGAP_EV_STATIC_SUMMARY_SHA256,
        ),
        (
            "evidence/summaries/jgap-ev-emu.txt",
            JGAP_EV_EMU_SUMMARY_SHA256,
        ),
    ] {
        let bytes = summary_blob(&root, rel);
        assert_eq!(
            hex(&common::sha256(&bytes)),
            expect,
            "{rel} SHA-256 偏离登记锚"
        );
    }
    // 摘要钉值行复读（§Q8 静态段＋E7 emu 段）。
    let static_text = std::fs::read_to_string(root.join("evidence/summaries/jgap-ev-static.txt"))
        .expect("静态摘要在仓");
    for pin in [
        "[PASS] Q8.写站形态 [esi*4+0x6fbb80e0]=eax（sbb/inc 比较结果）",
        "[PASS] Q8.循环 0x40/0x20 步界",
        "初始化语义定谳：表[0x6fbb80e0][i]=(version_value≥[esi*4+0x6fb592c8] 无符号 sbb/inc 0/1)",
    ] {
        assert!(static_text.contains(pin), "静态摘要缺钉值行: {pin}");
    }
    let emu_text = std::fs::read_to_string(root.join("evidence/summaries/jgap-ev-emu.txt"))
        .expect("emu 摘要在仓");
    for pin in [
        "[PASS] E7.v=0,esi=0 → 写 0（0≥1 假）  ['0x0', '0xbeef']",
        "[PASS] E7.v=1,esi=0 → 写 1（1≥1 真）  ['0x1', '0xbeef']",
        "[PASS] E7.v=1,esi=1 → 写 0（1≥2 假）  ['0xdead', '0x0']",
        "[PASS] E7.v=2,esi=1 → 写 1（2≥2 真）  ['0xdead', '0x1']",
        "[PASS] E7.写门 v=1,esi=1 → jae 跳写（表保持毒化）  ['0xdead', '0xbeef']",
    ] {
        assert!(emu_text.contains(pin), "emu 摘要缺 E7 钉值行: {pin}");
    }
    // 阈值表（[0x6fb592c8]＝兼容矩阵第二行区；emu E7 行为对合）。
    assert_eq!(flow_save::VERSION_SUPPORTED_THRESHOLDS, [1, 2]);

    // E7 写值段四向量（绕门直驱＝version_supported_write_value；报值逐条）。
    for (tag, v, esi, expect) in [
        ("E7.v=0,esi=0", 0i32, 0usize, 0u32),
        ("E7.v=1,esi=0", 1, 0, 1),
        ("E7.v=1,esi=1", 1, 1, 0),
        ("E7.v=2,esi=1", 2, 1, 1),
    ] {
        assert_eq!(
            flow_save::version_supported_write_value(esi, v),
            expect,
            "{tag}（0x6f029a2a..0x6f029a3e 段真字节）"
        );
    }
    // 完整写门（E7 末向量）：v=1,esi=1 被 `jae` 跳写＝None（毒化保持同口径）。
    assert_eq!(
        flow_save::version_supported_slot_write(1, 1, GATES_PROVEN),
        None,
        "E7 写门 v=1,esi=1 jae 跳写"
    );

    // 单门独立跳写（None＝原槽值保留）。
    assert_eq!(
        flow_save::version_supported_slot_write(
            0,
            1,
            flow_save::VersionSupportedSlotGates {
                record_hit: false,
                version_string_match: true,
            }
        ),
        None,
        "门①记录未命中跳写（0x6f0299e0 je）"
    );
    assert_eq!(
        flow_save::version_supported_slot_write(
            0,
            1,
            flow_save::VersionSupportedSlotGates {
                record_hit: true,
                version_string_match: false,
            }
        ),
        None,
        "门③版本串失配跳写（0x6f029a26 je）"
    );
    assert_eq!(
        flow_save::version_supported_slot_write(0, 0, GATES_PROVEN),
        None,
        "门② index<version jae 跳写（0<0 假）"
    );

    // 初始化循环：新会话零表（BSS 语义）起步。
    let all_proven = [GATES_PROVEN; 2];
    let mut roc = [0, 0];
    flow_save::version_supported_table_init(&mut roc, 0, all_proven);
    assert_eq!(roc, [0, 0], "RoC（v=0）循环全跳写＝表保持零");
    let mut tft = [0, 0];
    flow_save::version_supported_table_init(&mut tft, 1, all_proven);
    assert_eq!(tft, [1, 0], "TFT（v=1）仅 slot0 写 1、slot1 jae 跳写");

    // 跳写保留原槽值（E7 毒化保持同口径）：预置毒值表过完整写门。
    let mut poison = [0xdead_i32, 0xbeef];
    flow_save::version_supported_table_init(&mut poison, 1, all_proven);
    assert_eq!(
        poison,
        [1, 0xbeef],
        "slot0 过门写 1、slot1 毒化保持（E7 ['0xdead','0xbeef']）"
    );
    let mut poison_roc = [0xdead_i32, 0xbeef];
    flow_save::version_supported_table_init(&mut poison_roc, 0, all_proven);
    assert_eq!(poison_roc, [0xdead, 0xbeef], "v=0 两槽全跳写＝毒化全保持");

    // 无符号比较机械边界（cmp/jae/sbb 全程无符号；-1 位型=0xffffffff）：
    // 门② 0,1 < 0xffffffff 过、写值 0xffffffff≥1/2 → [1,1]。机械转录推论，
    // 不宣称运行期 -1 哨兵行为（版本源 FUN_6f313340 沿留）。
    let mut sentinel = [0, 0];
    flow_save::version_supported_table_init(&mut sentinel, -1, all_proven);
    assert_eq!(sentinel, [1, 1], "无符号幂语机械推论（-1 位型）");

    // 读侧域外（查询参数 -1、2——VER-S1 直读面之外结构化拒面）。
    assert_eq!(
        flow_save::version_supported([1, 0], -1),
        None,
        "查询 -1 域外"
    );
    assert_eq!(flow_save::version_supported([1, 0], 2), None, "查询 2 域外");
}

#[test]
fn map_flag_vectors() {
    // MAPF-1：SetMapFlag(0x4000) set→0x4000、clr→0。
    assert_eq!(flow_save::apply_map_flag(0, 0x4000, true), 0x4000);
    assert_eq!(flow_save::apply_map_flag(0x4000, 0x4000, false), 0);
    // SetGameSpeed：MAP_LOCK_SPEED 置位静默忽略；否则钳 0..=2。
    assert_eq!(
        flow_save::game_speed_update(flow_save::MAP_LOCK_SPEED, 2),
        None
    );
    assert_eq!(flow_save::game_speed_update(0, 9), Some(2));
    assert_eq!(flow_save::game_speed_update(0, -1), Some(0));
}

#[test]
fn campaign_vectors() {
    // CAMP-1：RoC(1,2,3,4)→[1,3,2,4]；TFT(2)→静默忽略。
    let mut c = flow_save::CampaignUnlockState::default();
    for race in [1, 2, 3, 4] {
        assert_eq!(
            c.set_campaign_menu_race(race, 0),
            Some(flow_save::swap_orc_undead(race)),
            "RoC 生效"
        );
    }
    assert_eq!(c.menu_race_requests, vec![1, 3, 2, 4]);
    assert_eq!(c.set_campaign_menu_race(2, 1), None, "TFT 静默忽略");
    assert_eq!(c.menu_race_requests.len(), 4, "版本门未过不到达 Ex");
    // 每战役 u64 位图（E-0322 §①）。
    c.set_campaign_available(0, true);
    c.set_op_cinematic_available(0, true);
    c.set_ed_cinematic_available(0, true);
    c.set_mission_available(0, 0, true);
    c.set_mission_available(0, 58, true);
    c.set_mission_available(0, 64, true);
    c.set_mission_available(0, -1, true);
    assert_eq!(c.campaigns[&0], 1 << 63 | 1 << 62 | 1 << 61 | 1 | 1 << 58);
    assert!(
        c.bit_is_set(0, 1 << 63) && !c.bit_is_set(1, 1 << 63),
        "按战役分键"
    );
    c.set_campaign_available(0, false);
    assert!(!c.bit_is_set(0, 1 << 63));
    assert_eq!(
        flow_save::DEFAULT_DIFFICULTY,
        1,
        "新档案 Difficulty=1（NORMAL）"
    );
    assert_eq!(c.default_difficulty, flow_save::DEFAULT_DIFFICULTY);
    assert!(!c.tutorial_cleared, "新档案 TutorialCleared=0");
}

// ===== 路径安全 / 预载 / 作弊 / 荒地圆域 =====

#[test]
fn path_safety_preload_and_cheat() {
    // 0x6f1e2580 拒 ".." / ":"。
    assert!(flow_save::path_is_safe("save\\game1.w3z"));
    assert!(!flow_save::path_is_safe("..\\evil.w3z"));
    assert!(!flow_save::path_is_safe("C:\\evil.w3z"));
    // Preload 后缀门；`[mgr+0x10]` 单一超时槽：Start＝立即数 15000、End＝SSE 乘、
    // Ex＝0，后写覆盖；Refresh＝4。
    let mut p = flow_save::PreloadState::default();
    assert!(p.preload("war3mapImported\\Foo.mdx"));
    assert!(p.preload("War3MapPreview.tga"));
    assert!(!p.preload("readme.txt"));
    assert_eq!(p.rejected, 1);
    p.preload_start();
    assert_eq!(p.timeout_ms, Some(0x3a98));
    p.preload_end(15.0);
    assert_eq!(p.timeout_ms, Some(15000));
    p.preload_end_ex();
    assert_eq!(p.timeout_ms, Some(0));
    p.preload_refresh();
    assert_eq!(p.refresh_passed, Some(4));
    // PreloadGenEnd（E-0221 2026-12-07 增补 S5 组成）：头行（串内 \n）＋通道 CRLF、
    // 逐条（路径内 `\` 双写）＋CRLF、PreloadEnd 行（无 Start→[mgr+0xC]=0→
    // 数值=now/1000）＋CRLF、收尾行＋CRLF。
    p.preload_gen_end("out.txt", 2000);
    let script = p.generated_script.as_deref().unwrap();
    assert_eq!(
        script,
        format!(
            "{}{}\tcall Preload( \"war3mapImported\\\\Foo.mdx\" ){}\tcall Preload( \"War3MapPreview.tga\" ){}\tcall PreloadEnd( 2.0 ){}{}{}",
            flow_save::PRELOAD_GEN_HEADER,
            flow_save::PRELOAD_GEN_CHANNEL_EOL,
            flow_save::PRELOAD_GEN_CHANNEL_EOL,
            flow_save::PRELOAD_GEN_CHANNEL_EOL,
            flow_save::PRELOAD_GEN_CHANNEL_EOL,
            flow_save::PRELOAD_GEN_FOOTER,
            flow_save::PRELOAD_GEN_CHANNEL_EOL,
        )
    );
    assert_eq!(p.gen_filename.as_deref(), Some("out.txt"));
    // Cheat："=" 复用上一条；命中/未命中计数。
    let mut ch = flow_save::CheatState::default();
    assert_eq!(ch.cheat("=", |_| true), None, "\"=\" 而无上一条");
    assert_eq!(
        ch.cheat("greedisgood", |t| t == "greedisgood"),
        Some("greedisgood".into())
    );
    assert_eq!(
        ch.cheat("=", |t| t == "greedisgood"),
        Some("greedisgood".into()),
        "复用上一条"
    );
    assert_eq!((ch.dispatched, ch.unmatched), (2, 0));
    assert_eq!(ch.cheat("nope", |_| false), Some("nope".into()));
    assert_eq!((ch.dispatched, ch.unmatched), (2, 1));
    assert_eq!(ch.last.as_deref(), Some("nope"));
}

#[test]
fn blight_disc_cells_pure() {
    use std::collections::BTreeSet;
    // 圆心对齐到 128 格；判据＝格中心到对齐中心距离 ≤ 半径（软浮点）。
    let cells: BTreeSet<(i32, i32)> = world_aux::blight_disc_cells(0.0, 0.0, 200.0, None)
        .into_iter()
        .collect();
    assert_eq!(
        cells,
        BTreeSet::from([(-1, -1), (-1, 0), (0, -1), (0, 0)]),
        "r=200 含四格（格心距 √(64²+64²)≈90.5；邻格心 ≈202.4>200）"
    );
    assert!(
        world_aux::blight_disc_cells(0.0, 0.0, 0.0, None).is_empty(),
        "r=0 空"
    );
    assert!(
        world_aux::blight_disc_cells(0.0, 0.0, -5.0, None).is_empty(),
        "负半径空"
    );
    assert_eq!(
        world_aux::blight_cell_of(200.0, 300.0),
        (1, 2),
        "floor(v/128)"
    );
    assert_eq!(world_aux::blight_cell_of(-1.0, 127.9), (-1, 0));
    assert_eq!(world_aux::strip_extension("save\\game1.w3z"), "save\\game1");
    assert_eq!(world_aux::strip_extension("noext"), "noext");
    assert_eq!(world_aux::object_name_or_default(None), "Default string");
    assert_eq!(world_aux::range_index_pick(&[], 7), 0, "空池→0");
    assert_eq!(world_aux::range_index_pick(&[10, 20, 30], 0), 10);
    assert_eq!(world_aux::range_index_pick(&[10, 20, 30], 0xffff_ffff), 30);
    assert_eq!(
        world_aux::range_index_pick(&[10, 20, 30], 0x8000_0000),
        20,
        "rand×3>>32"
    );
}

/// E-0319 增补 Q8B-EV2 消费（SAVLD-W2，2026-12-07）：摘要 `e0319q8b-ev2-static.txt`
/// 机械对拍——C18 tag 三常量（A1/A3 listing imm 解析）、C19 +0x610 值域（A4 会话带
/// imm 写方解析）、C17 六站门序（A5 行序/门站偏移行解析＝盘门居首）、危险串直读、
/// C20 写档核门链（A7 call 序解析）与决策链向量。预期值全部机械解析自摘要不手抄。
#[test]
fn q8b_ev2_gate_order_tag_latch_and_cache_kernels() {
    use war3::world_runtime::misc_ui_flow::flow_save::{
        gamecache_ctx_ensure, gamecache_resolve_ladder, net_session_in_game_latch,
        net_session_tag_bnet_info, reload_game_caches_kernel_walk, save_cache_write_kernel_walk,
        CacheKernelGateInputs, CacheWriteKernelOutcome, ReloadKernelOutcome,
        ReloadKernelSourceInputs, CACHE_KERNEL_GATE_CHAIN, CAGENT_TAG_LGA_PLUS, DISK_IO_GATE_SITES,
        NET_SESSION_LATCH_DOMAIN, NET_SESSION_TAG_BNET, NET_SESSION_TAG_DOMAIN,
        SAVE_GAME_DANGER_LITERALS,
    };

    let root = Path::new(CORPUS).join("..").join("..");
    let raw = std::fs::read(root.join("evidence/summaries/e0319q8b-ev2-static.txt"))
        .expect("EV2 摘要在仓");
    let s_norm = String::from_utf8_lossy(&raw).replace("\r\n", "\n");
    assert_eq!(
        hex(&common::sha256(s_norm.as_bytes())),
        "0dd3b7c4b8a1b160ff40a3008b1702609347f005a7e3f5878b0c0735dff27801",
        "EV2 摘要 LF sha256（e0319.md 增补 Q8B-EV2 登记锚）"
    );
    let s = String::from_utf8_lossy(&raw);

    // ── C18：tag 三常量（A1 FUN_6f30e910 listing 的 cmp imm＋A3 BNet 站 0x6f30d9a4）。 ──
    let block = |start: &str, end: &str| -> Vec<String> {
        s.lines()
            .skip_while(|l| !l.contains(start))
            .take_while(|l| !l.contains(end))
            .map(String::from)
            .collect()
    };
    let imm_after = |line: &str, marker: &str| -> Option<u32> {
        let at = line.find(marker)?;
        let rest = line[at + marker.len()..].trim_start();
        let end = rest
            .find(|c: char| !c.is_ascii_hexdigit())
            .unwrap_or(rest.len());
        u32::from_str_radix(&rest[..end], 16).ok()
    };
    let e910_cmp_imms: Vec<u32> = block("[FUN_6f30e910]", "== A2")
        .iter()
        .filter(|l| l.contains(": cmp eax, 0x"))
        .filter_map(|l| imm_after(l, ": cmp eax, 0x"))
        .collect();
    assert_eq!(
        e910_cmp_imms,
        vec![0x4c4f_4f50, 0x4e4f_4e45],
        "A1：FUN_6f30e910 比较域＝POOL/NONE（E-0213 增补#2 NONE 勘误收口值）"
    );
    let bnet_line = s
        .lines()
        .find(|l| l.contains("0x6f30d9a4"))
        .expect("A3 BNet 站行");
    let bnet = imm_after(bnet_line, "0x2288], 0x").expect("BNet imm");
    assert_eq!(
        bnet, 0x424e_4554,
        "A3：FUN_6f30d990 比较域＝BNET（EV2 新录）"
    );
    assert_eq!(
        [
            NET_SESSION_TAG_DOMAIN[0],
            NET_SESSION_TAG_DOMAIN[1],
            NET_SESSION_TAG_DOMAIN[2]
        ],
        [
            ("NONE", e910_cmp_imms[1]),
            ("POOL", e910_cmp_imms[0]),
            ("BNET", bnet)
        ],
        "tag 三常量表＝listing 解析值（NONE/POOL 正身＝camstate const join）"
    );
    assert_eq!(NET_SESSION_TAG_BNET, bnet);
    assert!(
        !war3::camstate::state_tag_alive(e910_cmp_imms[1])
            && !war3::camstate::state_tag_alive(e910_cmp_imms[0])
            && war3::camstate::state_tag_alive(bnet),
        "FUN_6f30e910 形（camstate::state_tag_alive 单源）：NONE/POOL→0、BNET→1"
    );
    assert_eq!(
        net_session_tag_bnet_info(bnet, 0xabcd),
        0xabcd,
        "BNET→[+0x228c]"
    );
    assert_eq!(
        net_session_tag_bnet_info(e910_cmp_imms[0], 0xabcd),
        0,
        "POOL→0"
    );
    assert_eq!(
        net_session_tag_bnet_info(e910_cmp_imms[1], 0xabcd),
        0,
        "NONE→0"
    );

    // ── C19：+0x610 值域 {0,1}（A4 会话带 host=0x6f30 前缀的 imm 写站解析）。 ──
    let mut latch_imms = BTreeSet::new();
    for line in s.lines() {
        if !line.contains("mov dword ptr [") || !line.contains("+ 0x610], ") {
            continue;
        }
        if !line.contains("host=0x6f30") {
            continue; // 带外站（host 非 0x6f3xxxxx）＝他域异物滤除。
        }
        let at = line.find("+ 0x610], ").unwrap() + "+ 0x610], ".len();
        let rest = &line[at..];
        let tok = &rest[..rest.find(' ').unwrap_or(rest.len())];
        let v = match tok.strip_prefix("0x") {
            Some(h) => u32::from_str_radix(h, 16).unwrap(),
            None => tok.parse::<u32>().unwrap(),
        };
        latch_imms.insert(v);
    }
    assert_eq!(
        latch_imms.into_iter().collect::<Vec<_>>(),
        vec![0, 1],
        "A4 会话带 imm 写方值域＝{{0×5, 1×1}}→{{0,1}}（带外 0xffffffff 站 host≠0x6f30 被滤）"
    );
    assert_eq!(NET_SESSION_LATCH_DOMAIN, [0, 1]);
    assert!(net_session_in_game_latch(1) && !net_session_in_game_latch(0));
    assert!(
        !net_session_in_game_latch(2) && !net_session_in_game_latch(0xffff_ffff),
        "值域外＝非 latch（A2 sete 形只认 1）"
    );

    // ── C17：六站门序（A5 行序行解析＝gate 先于 evtwin/countgate/path；门站偏移列）。 ──
    let mut header_name = String::new();
    let mut orders: Vec<(String, u32, u32, Option<u32>, Option<u32>)> = Vec::new();
    for line in s.lines() {
        if line.contains(" 入口 0x6f1") && line.contains("（native_table）") {
            header_name = line.trim().split(' ').nth(1).unwrap_or("").to_string();
        }
        let Some(at) = line.find("行序：gate@") else {
            continue;
        };
        let tail = &line[at..];
        let field = |key: &str| -> Option<u32> {
            let p = tail.find(key)?;
            let rest = &tail[p + key.len()..];
            if rest.starts_with("None") {
                return None;
            }
            let end = rest
                .find(|c: char| !c.is_ascii_digit())
                .unwrap_or(rest.len());
            rest[..end].parse::<u32>().ok()
        };
        let gate = field("gate@").expect("gate@ 行号");
        let path = field("path@").expect("path@ 行号");
        let evt = field("evtwin@");
        let cnt = field("countgate@");
        orders.push((header_name.clone(), gate, path, evt, cnt));
    }
    assert_eq!(orders.len(), 6, "A5 六站行序行");
    for (name, gate, path, evt, cnt) in &orders {
        assert!(
            gate < path,
            "{name} 门先于路径检查（gate@{gate}<path@{path}）"
        );
        if let Some(e) = evt {
            assert!(gate < e, "{name} 门先于事件窗");
        }
        if let Some(c) = cnt {
            assert!(gate < c, "{name} 门先于重入/计数门 [0x3e8]");
        }
    }
    let copy = &orders.iter().find(|(n, ..)| n == "CopySaveGame").unwrap();
    assert!(
        copy.1 < copy.3.unwrap() && copy.3.unwrap() < copy.4.unwrap() && copy.4.unwrap() < copy.2,
        "CopySaveGame 门（{}）→事件窗（{}）→计数门（{}）→路径检查（{}）＝盘门居首且计数站先于路径",
        copy.1,
        copy.3.unwrap(),
        copy.4.unwrap(),
        copy.2
    );
    // 门站偏移：EV2 A5 PASS 行（`[PASS] A5.<名> 门站偏移=0x??  实际 +0x??`）↔ 站表第 4 列。
    for line in s.lines() {
        let Some(rest) = line.strip_prefix("[PASS] A5.") else {
            continue;
        };
        let Some(sp) = rest.find(" 门站偏移=0x") else {
            continue;
        };
        let name = &rest[..sp];
        let off_hex = &rest[sp + " 门站偏移=0x".len()..];
        let off = u32::from_str_radix(&off_hex[..2], 16).expect("偏移 hex");
        let row = DISK_IO_GATE_SITES
            .iter()
            .find(|(n, ..)| *n == name)
            .unwrap_or_else(|| panic!("{name} 在站表"));
        assert_eq!(row.3, off, "{name} 门站偏移列＝EV2 A5 解析值");
        assert_eq!(row.2 - row.1, off, "{name} 偏移＝站址−入口");
    }
    assert_eq!(
        DISK_IO_GATE_SITES.len(),
        7,
        "七站（+ReloadGameCachesFromDisk +0x7＝jgap-ev §Q8 站 0x6f1f2c47−入口 0x6f1f2c40）"
    );

    // 危险串直读（A5 常量行：`0x6f962f38 = b'..\x00\x00'   0x6f9670d0 = b':\x00\x00\x00'`）。
    let dline = s
        .lines()
        .find(|l| l.contains("0x6f962f38") && l.contains("b'"))
        .expect("危险串常量行");
    let mut parsed_danger: Vec<(&str, u32)> = Vec::new();
    for token in ["0x6f962f38", "0x6f9670d0"] {
        let at = dline.find(token).expect(token);
        let va = u32::from_str_radix(&dline[at + 2..at + 10], 16).unwrap();
        let b_at = dline[at + 10..].find("b'").expect("b' 引导") + at + 10 + 2;
        let raw_lit = dline[b_at..]
            .split("\\x")
            .next()
            .unwrap()
            .trim_end_matches('\'');
        let lit = match raw_lit {
            ".." => "..",
            ":" => ":",
            other => panic!("未知危险串字面量 {other}"),
        };
        parsed_danger.push((lit, va));
    }
    assert_eq!(
        SAVE_GAME_DANGER_LITERALS.to_vec(),
        parsed_danger,
        "危险串字面量表＝A5 直读（FUN_6f81915a 实参）"
    );

    // ── C20：写档核门链（A7 FUN_6f2293b0 listing 前 5 个 call 序）＋决策链向量。 ──
    let write_block = block("[FUN_6f2293b0]", "  [FUN_6f21a330]");
    let calls: Vec<u32> = write_block
        .iter()
        .filter(|l| l.contains(": call 0x"))
        .filter_map(|l| imm_after(l, ": call 0x"))
        .collect();
    assert_eq!(
        &calls[..5],
        &[
            0x6f30_e9a0,
            0x6f30_e910,
            0x6f21_4220,
            0x6f20_9810,
            0x6f21_5550
        ],
        "写档核门链 call 序（三门 e9a0/e910/6f214220→6f209810→6f215550）"
    );
    for (i, (name, va, pass_when)) in CACHE_KERNEL_GATE_CHAIN.iter().enumerate() {
        assert_eq!(va, &calls[i], "门链站 {i} VA＝listing");
        assert_eq!(*name, format!("FUN_{va:08x}"), "站名形＝FUN_ 地址");
        assert_eq!(
            *pass_when,
            i >= 2,
            "前两门 ==0 通过、后三门 !=0 通过（体未入档）"
        );
    }
    let gates_ok = CacheKernelGateInputs {
        in_game: false,
        not_single: false,
        gate_214220_zero: Some(false),
        gate_209810_zero: Some(false),
        gate_215550_zero: Some(false),
        cache_name_resolved: true,
    };
    assert_eq!(
        save_cache_write_kernel_walk(&gates_ok, 0, 0x800_000),
        CacheWriteKernelOutcome::Commit,
        "全门过＋idx<0x400＋payload==0x800000（ja 无符号>不越界）→Commit 站集"
    );
    assert_eq!(
        save_cache_write_kernel_walk(&gates_ok, 0x400, 0x800_000),
        CacheWriteKernelOutcome::IndexOobSkip { index_0x64: 0x400 },
        "[ctx+0x64] cmp 0x400; jae（站 0x6f229496/0x6f22949b）"
    );
    assert_eq!(
        save_cache_write_kernel_walk(&gates_ok, 0x3ff, 0x800_001),
        CacheWriteKernelOutcome::PayloadTooLargeSkip {
            payload_bytes: 0x800_001
        },
        "cmp [ebp-0x44c],0x800000; ja（站 0x6f2294c2/0x6f2294cc；伪码 <0x800001 字节等价形）"
    );
    for (gates, want) in [
        (
            CacheKernelGateInputs {
                in_game: true,
                ..gates_ok.clone()
            },
            CacheWriteKernelOutcome::GateAbort("FUN_6f30e9a0", 0x6f30_e9a0),
        ),
        (
            CacheKernelGateInputs {
                not_single: true,
                ..gates_ok.clone()
            },
            CacheWriteKernelOutcome::GateAbort("FUN_6f30e910", 0x6f30_e910),
        ),
        (
            CacheKernelGateInputs {
                gate_214220_zero: Some(true),
                ..gates_ok.clone()
            },
            CacheWriteKernelOutcome::GateAbort("FUN_6f214220", 0x6f21_4220),
        ),
        (
            CacheKernelGateInputs {
                gate_214220_zero: None,
                ..gates_ok.clone()
            },
            CacheWriteKernelOutcome::GateUnresolved("FUN_6f214220", 0x6f21_4220),
        ),
        (
            CacheKernelGateInputs {
                cache_name_resolved: false,
                ..gates_ok.clone()
            },
            CacheWriteKernelOutcome::NameStringNull,
        ),
    ] {
        assert_eq!(
            save_cache_write_kernel_walk(&gates, 0, 0),
            want,
            "写档核 abort/unresolved/名串向量"
        );
    }

    // 重载核决策链（0x1182 版本门＝站 0x6f21a4c7/0x6f21a4d1 jae）。
    let source = ReloadKernelSourceInputs {
        campaign_entry_exists: true,
        write_kernel_ok: false,
        param_1: 0,
        header_read_ok: true,
        store_open_ok: true,
    };
    assert_eq!(
        reload_game_caches_kernel_walk(&gates_ok, &source, 0x1182),
        ReloadKernelOutcome::CurrentFormatIngested {
            saved_version: 0x1182
        },
        "0x1182 jae→新格式支"
    );
    assert_eq!(
        reload_game_caches_kernel_walk(&gates_ok, &source, 0x1181),
        ReloadKernelOutcome::LegacyFormatRewritten {
            saved_version: 0x1181
        },
        "<0x1182 旧格式支→FUN_6f2293b0 重写"
    );
    assert_eq!(
        reload_game_caches_kernel_walk(
            &gates_ok,
            &ReloadKernelSourceInputs {
                header_read_ok: false,
                ..source
            },
            0x1182
        ),
        ReloadKernelOutcome::HeaderReadFail,
        "FUN_6f2f2830==0→esi=0"
    );
    assert_eq!(
        reload_game_caches_kernel_walk(
            &gates_ok,
            &ReloadKernelSourceInputs {
                store_open_ok: false,
                ..source
            },
            0x1182
        ),
        ReloadKernelOutcome::StoreOpenFail,
        "FUN_6f2f2530==0→esi=0"
    );
    assert_eq!(
        reload_game_caches_kernel_walk(
            &gates_ok,
            &ReloadKernelSourceInputs {
                campaign_entry_exists: false,
                ..source
            },
            0x1182
        ),
        ReloadKernelOutcome::SourceMissing,
        "OR 链全零（entry==0 ∧ param_1==0 ∧ 写档核败）"
    );
    assert_eq!(
        reload_game_caches_kernel_walk(
            &gates_ok,
            &ReloadKernelSourceInputs {
                campaign_entry_exists: false,
                param_1: 1,
                ..source
            },
            0x1182
        ),
        ReloadKernelOutcome::CurrentFormatIngested {
            saved_version: 0x1182
        },
        "OR 链 param_1≠0 支（ReloadGameCachesFromDisk 薄转发 push 1）"
    );

    // 两真体：惰建臂（FUN_6f1c3170）＋解析梯（FUN_6f1cf890 'lga+' 形）。
    assert_eq!(
        gamecache_ctx_ensure(0, || 0xdead_0000),
        (0xdead_0000, true, true)
    );
    assert_eq!(gamecache_ctx_ensure(5, || 0xdead_0000), (5, false, false));
    assert!(!gamecache_resolve_ladder(true, CAGENT_TAG_LGA_PLUS, true));
    assert!(
        !gamecache_resolve_ladder(false, 0x6c67_6167, true),
        "tag≠'lga+'"
    );
    assert!(
        !gamecache_resolve_ladder(false, CAGENT_TAG_LGA_PLUS, false),
        "存活门败"
    );
    assert!(gamecache_resolve_ladder(false, CAGENT_TAG_LGA_PLUS, true));
}

// ===== C25/C29（E-0319 增补 Q8B-EV4 消费，2026-12-08 Q8B-W3 窗；R179 契约）=====

/// C25：路径检查器 FUN_6f1e2580 参旗语义（EV4 §①；473B/132 条 cdecl ret 0x10；
/// EV5 §⑤⑥ C35/C36 已消除 `ExistenceUnresolved` 与 `relative_base` 沿留占位，改走
/// `PathNormContext`＋`GetFileAttributesA` 对偶实判）。
#[test]
fn e0319_q8b_ev4_c25_path_check_flags() {
    use flow_save::{
        existence_probe_select, path_check_walk, PathCheckDestSource, PathCheckFlags,
        PathCheckOutcome, PathNormContext, FILE_ATTRIBUTE_DIRECTORY, INVALID_FILE_ATTRIBUTES,
        PATH_CHECK_CAP, PATH_CHECK_DANGER_ORDER, PATH_CHECK_SITE_FLAGS,
    };
    // 参旗表：六站七值（Copy ×2 站同参）；p1 恒 0x104。
    assert_eq!(PATH_CHECK_CAP, 0x104);
    assert_eq!(PATH_CHECK_SITE_FLAGS.len(), 7);
    assert_eq!(PATH_CHECK_SITE_FLAGS[0], ("LoadGame", [false, true, false]));
    let save = PATH_CHECK_SITE_FLAGS
        .iter()
        .find(|(n, _)| *n == "SaveGame")
        .unwrap();
    assert_eq!(
        save.1,
        [false, false, false],
        "SaveGame 全零＝存在性归后续 FUN_6f1cabf0 存档链"
    );
    let rename2 = PATH_CHECK_SITE_FLAGS
        .iter()
        .find(|(n, _)| *n == "RenameSaveDirectory#2")
        .unwrap();
    assert_eq!(rename2.1, [true, false, true], "Rename#2 无规范化对象源");
    // 危险串自检两道体序：先 ":"（0x6f9670d0）后 ".."（0x6f962f38）——EV4 定谳＝检查器
    // 本体自含（EV2 A5 再勘候选归归属窗；拒面行为两读法一致）。
    assert_eq!(PATH_CHECK_DANGER_ORDER[0], (":", 0x6f967_0d0));
    assert_eq!(PATH_CHECK_DANGER_ORDER[1], ("..", 0x6f962_f38));
    // 体序①：null/空串拒（dest[0]=0＋eax=0）。
    let flags = |tb: bool, ns: bool, ex: bool| PathCheckFlags {
        capacity: PATH_CHECK_CAP,
        trailing_backslash: tb,
        normalized_source: ns,
        existence_check: ex,
    };
    let ctx = PathNormContext {
        game_state_present: true,
        game_flags_34: flow_save::CUSTOM_SAVES_FLAG_BIT,
        active_profile: Some("P1"),
        work_dir_prefix: "W:\\",
        ..PathNormContext::default()
    };
    assert_eq!(
        path_check_walk(None, flags(false, true, false), &ctx, |_| 0),
        PathCheckOutcome::NullOrEmpty
    );
    assert_eq!(
        path_check_walk(Some(""), flags(false, true, false), &ctx, |_| 0),
        PathCheckOutcome::NullOrEmpty
    );
    // 体序②：危险串自检（任一命中即拒）。
    assert_eq!(
        path_check_walk(Some("a:b"), flags(false, true, false), &ctx, |_| 0),
        PathCheckOutcome::DangerLiteral(":")
    );
    assert_eq!(
        path_check_walk(Some("a..b"), flags(false, true, false), &ctx, |_| 0),
        PathCheckOutcome::DangerLiteral("..")
    );
    // 体序⑨：p4 存在性对偶（EV5 G5 C35 消除 ExistenceUnresolved 占位）。
    assert_eq!(
        existence_probe_select(true),
        0x6f15_6550,
        "p2≠0 → FUN_6f156550 目录存在性"
    );
    assert_eq!(existence_probe_select(false), 0x6f15_6850);
    assert_eq!(
        path_check_walk(Some("ok"), flags(false, false, true), &ctx, |_| {
            INVALID_FILE_ATTRIBUTES
        }),
        PathCheckOutcome::ExistenceFail {
            probe_va: 0x6f15_6850,
            probed_path: "W:\\Save\\P1\\ok".to_string(),
            dest_path: "Save\\P1\\ok".to_string(),
        },
        "p4≠0 经 GetFileAttributesA=-1 实判失败（0x6f1e2740 保留 dest_path）"
    );
    assert_eq!(
        path_check_walk(Some("ok"), flags(false, false, true), &ctx, |_| {
            FILE_ATTRIBUTE_DIRECTORY
        }),
        PathCheckOutcome::ExistenceFail {
            probe_va: 0x6f15_6850,
            probed_path: "W:\\Save\\P1\\ok".to_string(),
            dest_path: "Save\\P1\\ok".to_string(),
        },
        "p2==0 走 FUN_6f156850 拒目录位 0x10"
    );
    // 体序⑧：p3 选终拷源（≠0=规范化对象／==0=中间缓冲）。LoadGame 形 (p2,p3,p4)=
    // (0,1,0)＝p3=1 规范化对象源；Exists 形 (0,0,1)＝p3=0 中间缓冲＋存在性。
    match path_check_walk(Some("ok"), flags(false, true, false), &ctx, |_| 0) {
        PathCheckOutcome::Accepted {
            dest_source,
            dest_path,
            ..
        } => {
            assert_eq!(dest_source, PathCheckDestSource::NormalizedObject);
            assert_eq!(dest_path, "W:\\Save\\P1\\ok");
        }
        other => panic!("LoadGame 形应接受：{other:?}"),
    }
    match path_check_walk(Some("ok"), flags(false, false, true), &ctx, |_| 0x20) {
        PathCheckOutcome::Accepted {
            dest_source,
            dest_path,
            ..
        } => {
            assert_eq!(dest_source, PathCheckDestSource::IntermediateBuffer);
            assert_eq!(dest_path, "Save\\P1\\ok");
        }
        other => panic!("Exists 形普通文件应接受：{other:?}"),
    }
    // 六站参元组机械序：SaveGameExists/Copy p4=1；Remove/Rename#1 目录形。
    assert_eq!(PATH_CHECK_SITE_FLAGS[1].0, "SaveGameExists");
    assert!(PATH_CHECK_SITE_FLAGS[1].1[2]);
    assert_eq!(PATH_CHECK_SITE_FLAGS[6].0, "CopySaveGame");
    assert!(PATH_CHECK_SITE_FLAGS[6].1[2]);
}

// ===== C35/C36（E-0319 增补 Q8B-EV5 消费，2026-12-08 Q8B-W4 窗；R189 契约）=====

/// C35+C36：存在性查询对偶（FUN_6f156550/6f156850/6f156c60）＋路径规范化链五体
/// （FUN_6f1e77e0/6f1c2ec0/6f1cb4e0/6f154050/6f1fb720/6f2a2070）＋11 枚 Storm IAT 桩。
/// 预期值与锚点全部机械解析自 `evidence/summaries/e0319q8e-ev5-static.txt`（52/52 PASS）。
#[test]
fn e0319_q8b_ev5_c35_c36_existence_dual_and_path_norm() {
    use flow_save::{
        custom_saves_gate, dir_exists_eval, existence_dual_eval, file_exists_eval,
        format_save_root, get_file_attributes_wrap, normalize_save_path, path_basename,
        path_check_walk, path_format_literals, strip_extension_inplace, OverrideMapPathBuffer,
        PathCheckDestSource, PathCheckFlags, PathCheckOutcome, PathNormContext, SaveRootBranch,
        CUSTOM_SAVES_FLAG_BIT, DAT_OVERRIDE_MAP_PATH_VA, FILE_ATTRIBUTE_DIRECTORY, FN_BASENAME,
        FN_CUSTOM_SAVES_GATE, FN_DIR_EXISTS, FN_FILE_EXISTS, FN_GET_FILE_ATTRIBUTES,
        FN_OVERRIDE_MAP_PATH_GET, FN_OVERRIDE_MAP_PATH_SET, FN_SAVE_ROOT_FORMAT,
        FN_STRIP_EXTENSION_INPLACE, IAT_GET_FILE_ATTRIBUTES_A, INVALID_FILE_ATTRIBUTES,
        NULL_PATH_ASSERT_CODE, PATH_BUF_CAP, PATH_CHECK_CAP, STORM_IAT_STUBS,
    };

    // EV5 摘要 SHA-256 机械钉＋52/52 自检行。
    let root = Path::new(CORPUS).join("..").join("..");
    let raw = summary_blob(&root, "evidence/summaries/e0319q8e-ev5-static.txt");
    assert_eq!(
        hex(&common::sha256(&raw)),
        "722f9c9e2e8a06231ad667113b71470cab8021b849a5c9b8aca693ad9861b3e6",
        "e0319q8e-ev5-static.txt SHA-256（R189 登记锚）"
    );
    let text = String::from_utf8(raw).expect("UTF-8 摘要");
    assert!(text.contains("== 自检：52/52 PASS，0 FAIL =="));

    // G5/G6 关键反汇编锚机械复读。
    for anchor in [
        "0x6f156563: test al, 0x10",
        "0x6f156565: je 0x6f15656d",
        "0x6f156863: test al, 0x10",
        "0x6f156865: jne 0x6f15686d",
        "0x6f156c64: push 0x57",
        "0x6f156c6f: call dword ptr [0x6f94e194]",
        "IAT 0x6f94e194 = ('KERNEL32.dll', 'GetFileAttributesA')",
        "0x6f1e77ec: test byte ptr [eax + 0x34], 8",
        "0x6f1c2ec7: cmp byte ptr [0x6fbe4240], cl",
        "0x6f1cb4f1: push 0x6fbe4240",
        "0x6f2a2089: call 0x6f30e910",
        "0x6f15405a: mov dl, 0x5c",
        "0x6f154064: mov dl, 0x2f",
        "0x6f1fb733: cmp cl, 0x2e",
        "0x6f1fb738: cmp cl, 0x5c",
    ] {
        assert!(text.contains(anchor), "EV5 G5/G6 关键行缺失：{anchor}");
    }

    // 机械解析 G6 11 枚 Storm IAT 桩行并与 STORM_IAT_STUBS 逐条对拍。
    let mut parsed_stubs: Vec<(u32, u32, u32)> = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("0x6f12") {
            if let Some((va_tail, rhs)) = rest.split_once(" -> jmp [") {
                let stub_va = u32::from_str_radix(&format!("6f12{va_tail}"), 16).unwrap();
                let (iat_hex, ord_part) = rhs.split_once("] = ('Storm.dll', 'Ordinal_").unwrap();
                let iat_va = u32::from_str_radix(iat_hex.strip_prefix("0x").unwrap(), 16).unwrap();
                let ord: u32 = ord_part.trim_end_matches("')").parse().unwrap();
                parsed_stubs.push((stub_va, iat_va, ord));
            }
        }
    }
    assert_eq!(parsed_stubs.len(), 11, "G6 Storm IAT 桩恰 11 枚");
    assert_eq!(parsed_stubs.as_slice(), &STORM_IAT_STUBS);

    // 路径格式串直读行对拍。
    let fmt_line = text
        .lines()
        .find(|l| l.contains("路径格式串直读："))
        .expect("G6 路径格式串直读行");
    for (lit, va) in [
        path_format_literals::SAVE_MULTIPLAYER_FMT,
        path_format_literals::SAVE_PROFILE_FMT,
        path_format_literals::SAVE_WORLDEDIT_FMT,
        path_format_literals::CUSTOM_SAVES_DIR,
        path_format_literals::TRIPLE_JOIN_FMT,
    ] {
        let escaped = lit.replace('\\', "\\\\");
        let needle = format!("{va:#x}='{escaped}'");
        assert!(fmt_line.contains(&needle), "格式串行应含 {needle}");
    }

    // 常量 VA 锚对拍。
    assert_eq!(FN_DIR_EXISTS, 0x6f15_6550);
    assert_eq!(FN_FILE_EXISTS, 0x6f15_6850);
    assert_eq!(FN_GET_FILE_ATTRIBUTES, 0x6f15_6c60);
    assert_eq!(IAT_GET_FILE_ATTRIBUTES_A, 0x6f94_e194);
    assert_eq!(NULL_PATH_ASSERT_CODE, 0x57);
    assert_eq!(FN_CUSTOM_SAVES_GATE, 0x6f1e_77e0);
    assert_eq!(FN_OVERRIDE_MAP_PATH_GET, 0x6f1c_2ec0);
    assert_eq!(FN_OVERRIDE_MAP_PATH_SET, 0x6f1c_b4e0);
    assert_eq!(DAT_OVERRIDE_MAP_PATH_VA, 0x6fbe_4240);
    assert_eq!(FN_BASENAME, 0x6f15_4050);
    assert_eq!(FN_STRIP_EXTENSION_INPLACE, 0x6f1f_b720);
    assert_eq!(FN_SAVE_ROOT_FORMAT, 0x6f2a_2070);

    // C35 存在性对偶向量矩阵。
    let null_wrap = get_file_attributes_wrap(None, |_| panic!("null 不调 API"));
    assert_eq!(null_wrap.attrs, 0);
    assert!(null_wrap.asserted_null);
    for (attrs, want_dir, want_file) in [
        (INVALID_FILE_ATTRIBUTES, false, false),
        (FILE_ATTRIBUTE_DIRECTORY, true, false),
        (FILE_ATTRIBUTE_DIRECTORY | 0x01, true, false),
        (0x20, false, true),
        (0x00, false, true),
    ] {
        assert_eq!(dir_exists_eval(Some("p"), |_| attrs), want_dir);
        assert_eq!(file_exists_eval(Some("p"), |_| attrs), want_file);
        assert_eq!(existence_dual_eval(true, Some("p"), |_| attrs), want_dir);
        assert_eq!(existence_dual_eval(false, Some("p"), |_| attrs), want_file);
    }
    assert!(!dir_exists_eval(Some(""), |_| FILE_ATTRIBUTE_DIRECTORY));
    assert!(!file_exists_eval(Some(""), |_| 0x20));

    // C36 五体纯核＋全链集成向量。
    assert!(!custom_saves_gate(false, CUSTOM_SAVES_FLAG_BIT));
    assert!(!custom_saves_gate(true, 0));
    assert!(custom_saves_gate(true, CUSTOM_SAVES_FLAG_BIT));

    let mut ov = OverrideMapPathBuffer::new();
    assert_eq!(ov.get(), None);
    let long = "x".repeat(300);
    ov.set(Some(&long));
    assert_eq!(ov.get().unwrap().len(), PATH_BUF_CAP - 1, "cap 0x104 截断");
    ov.set(Some("Maps\\Download/Custom.v2.w3x"));
    assert_eq!(ov.get(), Some("Maps\\Download/Custom.v2.w3x"));

    assert_eq!(
        path_basename("Maps\\FrozenThrone/BootyBay.w3x", PATH_BUF_CAP),
        "BootyBay.w3x"
    );
    assert_eq!(strip_extension_inplace("Custom.v2.w3x"), "Custom.v2");
    assert_eq!(strip_extension_inplace("a.b\\c"), "a.b\\c");
    assert_eq!(strip_extension_inplace("a.b/c"), "a");

    assert_eq!(
        format_save_root("s.w3z", true, Some("Hero"), PATH_BUF_CAP),
        (
            "Save\\Multiplayer\\s.w3z".to_string(),
            SaveRootBranch::Multiplayer
        )
    );
    assert_eq!(
        format_save_root("s.w3z", false, Some("Hero"), PATH_BUF_CAP),
        ("Save\\Hero\\s.w3z".to_string(), SaveRootBranch::Profile)
    );
    assert_eq!(
        format_save_root("s.w3z", false, None, PATH_BUF_CAP),
        (
            "Save\\WorldEdit\\s.w3z".to_string(),
            SaveRootBranch::WorldEdit
        )
    );

    // 端到端：bit3==0 进 CustomSaves、覆盖源优先于 CGameState+0x30+0x24、RemoveSaveDirectory
    // 目录形 (p2=1,p3=1,p4=1) 补尾反斜杠且探针查 &buf-0x20c 确认目录属性。
    let ctx = PathNormContext {
        game_state_present: true,
        game_flags_34: 0,
        override_map_path: ov.get(),
        game_state_map_path: Some("Maps\\ShouldNotUse.w3m"),
        multiplayer_gate_e910: false,
        active_profile: Some("Arthas"),
        work_dir_prefix: "D:\\WC3\\",
    };
    let norm = normalize_save_path("slotA", true, &ctx);
    assert!(norm.entered_custom_saves);
    assert_eq!(norm.rebased_rel, "CustomSaves\\Custom.v2\\slotA");
    assert_eq!(
        norm.intermediate_108,
        "Save\\Arthas\\CustomSaves\\Custom.v2\\slotA\\"
    );
    assert_eq!(
        norm.full_20c,
        "D:\\WC3\\Save\\Arthas\\CustomSaves\\Custom.v2\\slotA\\"
    );

    let mut probed = String::new();
    let res = path_check_walk(
        Some("slotA"),
        PathCheckFlags {
            capacity: PATH_CHECK_CAP,
            trailing_backslash: true,
            normalized_source: true,
            existence_check: true,
        },
        &ctx,
        |p| {
            probed = p.to_string();
            FILE_ATTRIBUTE_DIRECTORY
        },
    );
    assert_eq!(
        probed,
        "D:\\WC3\\Save\\Arthas\\CustomSaves\\Custom.v2\\slotA\\"
    );
    assert_eq!(
        res,
        PathCheckOutcome::Accepted {
            dest_source: PathCheckDestSource::NormalizedObject,
            dest_path: probed,
            normalized: norm,
        }
    );

    // 清除覆盖源后回退到 [CGameState+0x30]+0x24。
    ov.set(None);
    let ctx_fb = PathNormContext {
        game_state_present: true,
        game_flags_34: 0,
        override_map_path: ov.get(),
        game_state_map_path: Some("Maps\\ShouldNotUse.w3m"),
        multiplayer_gate_e910: false,
        active_profile: Some("Arthas"),
        work_dir_prefix: "D:\\WC3\\",
    };
    let norm_fb = normalize_save_path("slotA", false, &ctx_fb);
    assert_eq!(norm_fb.rebased_rel, "CustomSaves\\ShouldNotUse\\slotA");
}

/// C29：借出链上游（EV4 §⑤；FUN_6f1c12d0 惰建链体级闭合）。
#[test]
fn e0319_q8b_ev4_c29_borrow_chain() {
    use flow_save::{
        agl_context_layout, borrow_chain, borrow_chain_walk, CAGENT_TAG_LGA_PLUS,
        FN_GAMECACHE_TAG_GETTER, GAMECACHE_TAG_GCCM,
    };
    // 'gccm' tag getter（6B/2 条 mov eax,0x6763636d; ret；BE 读序惯形）。
    assert_eq!(GAMECACHE_TAG_GCCM, 0x6763_636d);
    assert_eq!(FN_GAMECACHE_TAG_GETTER, 0x6f21_4c20);
    // AGILE 表查钉（E-0239 事实2 在档；本窗字节钉）。
    assert_eq!(borrow_chain::AGILE_TABLE_VA, 0x6fbb_82bc);
    assert_eq!(borrow_chain::FN_AGILE_HASH, 0x6f17_a710);
    assert_eq!(borrow_chain::NODE_DOMAIN_OBJ, 0x70);
    // +agl 上下文布局（FUN_6f038b20 96B/26 条 ret 4）：{+0='lga+',+4=tag,+0xc=FUN_6f038a60
    // 结果,+0x10=域对象,+0x14..+0x20=0,+0x24/+0x28=-1}。
    assert_eq!(agl_context_layout::MAGIC, 0);
    assert_eq!(agl_context_layout::TAG, 4);
    assert_eq!(agl_context_layout::FIELD_C, 0xc);
    assert_eq!(agl_context_layout::DOMAIN_OBJ, 0x10);
    assert_eq!(agl_context_layout::ZERO_SPAN, (0x14, 0x20));
    assert_eq!(agl_context_layout::SENTINEL_A, 0x24);
    assert_eq!(agl_context_layout::SENTINEL_B, 0x28);
    assert_eq!(CAGENT_TAG_LGA_PLUS, 0x2b61_676c, "+0 magic 'lga+'");
    // is-derived 门钉（FUN_6f02fbf0 33B/11 条；E-0239 事实4/E-0215 事实③ 在档）。
    assert_eq!(borrow_chain::FN_IS_DERIVED_GATE, 0x6f02_fbf0);
    assert_eq!(borrow_chain::IS_DERIVED_TAG_PIN, 0x2b61_6761);
    assert_eq!(borrow_chain::IS_DERIVED_TAIL_JMP, 0x6f02_fc20);
    // 链决策：AGILE 未命中沿留／命中借出（FUN_6f1012b0 原语在档 E-0245 §33/R166）。
    assert_eq!(borrow_chain::FN_BORROW, 0x6f10_12b0);
    assert_eq!(
        borrow_chain_walk(None),
        flow_save::BorrowChainOutcome::AgileMiss
    );
    assert_eq!(
        borrow_chain_walk(Some(0x6fbe_0000)),
        flow_save::BorrowChainOutcome::Borrowed {
            domain_obj: 0x6fbe_0000
        }
    );
}
