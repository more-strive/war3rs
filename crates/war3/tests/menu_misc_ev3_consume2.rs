//! MENU-EV3 三件消费验收套件（M-MISC-W2，2026-12-06）。
//!
//! 预期值全部**机械解析**自三份取证摘要（探针 --check 逐字节一致的同一档）：
//! - `evidence/summaries/e0331c-menu-ev3-rowtext.txt`（32/32；§R5 六向量＝
//!   uc_emu32 Storm.dll 真体执行结果，静态站＝零桥字节钉）；
//! - `evidence/summaries/e0273b-menu-ev3-teamsetup.txt`（39/39；全静态字节钉）；
//! - `evidence/summaries/e0334c-menu-ev3-misc.txt`（25/25；全静态字节钉）。
//!
//! 分级：§R5 有执行向量＝按向量落按向量验；其余一律只有静态字节钉＝按钉落、
//! 断言处标「静态钉级」（摘要没钉到的细节不补猜——含：FUN_6f2c5c80「行」缓冲
//! 归属未钉〔接线点登记不接线〕、apply[15] 两支通道→shl 装配序未钉〔显式输入
//! 枚举〕）。
//!
//! - (a)：Storm 串三原语（#501/#503/#506 真体向量）＋`game_list_row_text`
//!   七站序（静态钉级）；
//! - (b)：屏 21 槽3 转发体＋TeamSetup/PlayerSlot 跳表锚表＋case0xb 线性查行
//!   环＋0xa/0xb、case3/4 勘误采纳（静态钉级）；
//! - (c)：SetText +0x254 旁路负锚＋apply[15]/apply[23] 色通道纯核＋
//!   `FUN_6f0e2ac0` 谓词四步短路序（静态钉级）。

mod common;

use std::path::Path;

use common::sha256;

// ─────────────────────────
// 摘要机械解析
// ─────────────────────────

const SUMMARY_ROWTEXT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0331c-menu-ev3-rowtext.txt"
);
const SUMMARY_TEAMSETUP: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0273b-menu-ev3-teamsetup.txt"
);
const SUMMARY_MISC: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0334c-menu-ev3-misc.txt"
);

const SUMMARY_ROWTEXT_SHA256_LF: &str =
    "14f317129f555a40fe21d9e242354411445bf20c3125b275fc1a78718efe27ed";
const SUMMARY_TEAMSETUP_SHA256_LF: &str =
    "1e84b476b75354d7063a427eb0bbeaf21ca3c91d12b0b9509a0b7b38b0ae5e7c";
const SUMMARY_MISC_SHA256_LF: &str =
    "b628dfe7596264878b3c79aa0a71e04d1b46eab2f0d645980f09c530fef4d110";
const PROBE_MISC: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/parsers/probe_e0334c_menu_ev3_misc.py"
);

fn load_summary_lf(path: &str) -> String {
    let bytes = std::fs::read(Path::new(path)).expect("read summary");
    let lf: Vec<u8> = bytes.into_iter().filter(|&b| b != b'\r').collect();
    String::from_utf8(lf).expect("summary utf8")
}

fn summary_sha256_lf(path: &str) -> String {
    let bytes = std::fs::read(Path::new(path)).expect("read summary");
    let lf: Vec<u8> = bytes.into_iter().filter(|&b| b != b'\r').collect();
    let h = sha256(&lf);
    h.iter().map(|b| format!("{b:02x}")).collect()
}

fn line_with<'a>(s: &'a str, needle: &str) -> &'a str {
    s.lines()
        .find(|l| l.contains(needle))
        .unwrap_or_else(|| panic!("summary line not found: {needle}"))
}

/// `key` 之后的 `0x…` 十六进制位型（到首个非 hex 字符为止）。
fn hex_bits_after(s: &str, key: &str) -> u32 {
    let i = s
        .find(key)
        .unwrap_or_else(|| panic!("key {key:?} not in: {s}"))
        + key.len();
    let rest = &s[i..];
    assert!(rest.starts_with("0x"), "expected 0x after {key:?}: {s}");
    let end = rest[2..]
        .find(|c: char| !c.is_ascii_hexdigit())
        .map_or(rest.len(), |e| e + 2);
    u32::from_str_radix(&rest[2..end], 16).expect("hex bits")
}

/// 摘要行内 Python bytes 字面量 `b'…'` 的解析（\xNN 十六进制转义＋直通字节；
/// 摘要行均 ASCII 安全字面量——探针 print 的 repr 形）。
fn parse_bytes_lit(s: &str, key: &str) -> Vec<u8> {
    let i = s
        .find(key)
        .unwrap_or_else(|| panic!("key {key:?} not in: {s}"))
        + key.len();
    let rest = &s[i..];
    assert!(rest.starts_with("b'"), "expected b' after {key:?}: {s}");
    let rest = &rest[2..];
    let end = rest
        .find('\'')
        .unwrap_or_else(|| panic!("unterminated bytes literal: {s}"));
    let body = &rest[..end];
    let mut out = Vec::new();
    let bb = body.as_bytes();
    let mut i = 0;
    while i < bb.len() {
        if bb[i] == b'\\' {
            match bb[i + 1] {
                b'x' => {
                    let hex = std::str::from_utf8(&bb[i + 2..i + 4]).expect("hex escape utf8");
                    out.push(u8::from_str_radix(hex, 16).expect("hex escape"));
                    i += 4;
                }
                b'0' => {
                    out.push(0);
                    i += 2;
                }
                other => panic!("unsupported escape \\{} in: {s}", other as char),
            }
        } else {
            out.push(bb[i]);
            i += 1;
        }
    }
    out
}

/// 摘要行内 `（eax=0x…）` 返回值解析。
fn parse_eax(s: &str) -> u32 {
    hex_bits_after(s, "eax=")
}

// ─────────────────────────
// (a) LAN 房间列表行文本装配（E-0331 增补未决③）
// ─────────────────────────

/// §R5 六向量：Storm 真体执行结果位级（uc_emu32；探针 R5 段 got= 即真字节）。
#[test]
fn a01_storm_primitives_emu_vectors() {
    let s = load_summary_lf(SUMMARY_ROWTEXT);
    assert_eq!(
        summary_sha256_lf(SUMMARY_ROWTEXT),
        SUMMARY_ROWTEXT_SHA256_LF
    );

    // R5.snprintf：Storm!#578(buf,0x40,"(%u/%u)%s",3,8,"OBSERVERS")（eax=0xe）。
    let line = line_with(&s, "R5.snprintf");
    assert_eq!(
        parse_bytes_lit(line, "→"),
        b"(3/8)OBSERVERS".to_vec(),
        "静态钉级之上：#578 有界格式化执行向量"
    );
    assert_eq!(parse_eax(line), 0xe);

    // R5.501_overwrite：dst 预填 'AAA…'→尾部原字节保留；返回拷贝长度 2。
    let line = line_with(&s, "R5.501_overwrite");
    assert_eq!(parse_bytes_lit(line, "→"), b"BC\x00AAAAA".to_vec());
    assert_eq!(parse_eax(line), 2);

    // R5.501_cap：cap−1 字符＋NUL@dst[3]；返回 3。
    let line = line_with(&s, "R5.501_cap");
    assert_eq!(parse_bytes_lit(line, "→"), b"012\x00AA".to_vec());
    assert_eq!(parse_eax(line), 3);

    // R5.503_cat：dst 的 NUL 处接续 src；返回新长度 7。
    let line = line_with(&s, "R5.503_cat：");
    assert_eq!(parse_bytes_lit(line, "→"), b"HelloBC\x00".to_vec());
    assert_eq!(parse_eax(line), 7);

    // R5.503_cat_empty：追加＋cap−1 守卫 NUL@dst[7]；返回 2。
    let line = line_with(&s, "R5.503_cat_empty");
    let got = parse_bytes_lit(line, "→");
    assert_eq!(&got[..3], b"BC\x00");
    assert_eq!(got[7], 0, "cap−1 守卫 NUL@dst[7]");
    assert_eq!(parse_eax(line), 2);

    // R5.503_cat_nonul：串尾扫描越出 cap ⇒ 不拷贝、仅守卫 NUL@dst[7]，src 不动。
    let line = line_with(&s, "R5.503_cat_nonul");
    let got = parse_bytes_lit(line, "→");
    assert_eq!(got, b"AAAAAAA\x00".to_vec());
    assert_eq!(parse_eax(line), 7, "返回 cap−1");

    // R5.506_strlen（行尾无 eax= 形——解析 `→4` 十进制）。
    let line = line_with(&s, "R5.506_strlen");
    let i = line.find("→").expect("arrow key") + "→".len();
    let rest = &line[i..];
    let end = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    assert_eq!(
        rest[..end].parse::<u32>().expect("dec"),
        4,
        "strlen(\"abcd\")=4"
    );
}

/// §R1/§R4 七站与 IAT 桩静态钉（键/字面量/格式串/常数/IAT 槽机械解析）。
#[test]
fn a02_row_text_station_pins() {
    use war3::glue::lansession::lmjoin_sel_e0331 as m;
    let s = load_summary_lf(SUMMARY_ROWTEXT);

    // 键与字面量 VA（§R1 第 9–12、24 行）。
    assert_eq!(
        hex_bits_after(line_with(&s, "R1.key_obs"), "＝mov ecx,"),
        m::GAMELIST_OBSERVERS_KEY_VA
    );
    assert_eq!(
        hex_bits_after(line_with(&s, "R1.key_ref"), "＝mov ecx,"),
        m::GAMELIST_REFEREES_KEY_VA
    );
    assert_eq!(
        hex_bits_after(line_with(&s, "R1.fmt"), "格式串 "),
        m::GAMELIST_ROW_FMT_VA
    );
    assert_eq!(
        hex_bits_after(line_with(&s, "R1.col503_色彩头"), "＝有界追加（行,"),
        m::GAMELIST_ROW_COLOR_HEAD_VA
    );
    assert_eq!(
        hex_bits_after(line_with(&s, "R1.col503_色彩尾"), "＝有界追加（行,"),
        m::GAMELIST_ROW_COLOR_TAIL_VA
    );
    // 常数 0.3375（§R1.const；bytes cdccac3e 无 0x 前缀——raw hex 小端序解析）。
    let line = line_with(&s, "R1.const");
    let raw = &line[line.find("（bytes ").expect("bytes key") + "（bytes ".len()..];
    let mut le = [0u8; 4];
    for (i, b) in le.iter_mut().enumerate() {
        *b = u8::from_str_radix(&raw[i * 2..i * 2 + 2], 16).expect("hex");
    }
    assert_eq!(
        u32::from_le_bytes(le),
        m::GAME_LIST_ROW_MAX_W.to_bits(),
        "0x6f986398 bytes cdccac3e"
    );
    // IAT 槽四枚（§R4）。
    assert_eq!(
        hex_bits_after(line_with(&s, "R4.storm501"), "＝jmp ["),
        m::IAT_STORM_501
    );
    assert_eq!(
        hex_bits_after(line_with(&s, "R4.storm503"), "＝jmp ["),
        m::IAT_STORM_503
    );
    assert_eq!(
        hex_bits_after(line_with(&s, "R4.storm578"), "＝jmp ["),
        m::IAT_STORM_578
    );
    assert_eq!(
        hex_bits_after(line_with(&s, "R4.storm506"), "＝jmp ["),
        m::IAT_STORM_506
    );
    // 两谓词位（§R3：shr 4／shr 0x16）。
    assert_eq!(m::ADV_FLAG_OBSERVERS, 1 << 4);
    assert_eq!(m::ADV_FLAG_REFEREES, 1 << 0x16);
    // 整函数与七站 VA 锚（§R0/R1 行）。
    assert_eq!(m::FN_GAME_LIST_ROW_TEXT, 0x6f2c_5c80);
    assert_eq!(m::FN_ROW_TEXT_PRED_OBSERVERS, 0x6f2c_6c20);
    assert_eq!(m::FN_ROW_TEXT_PRED_REFEREES, 0x6f2e_0990);
    assert_eq!(m::FN_MEASURE_WIDTH, 0x6f17_fb90);
    assert_eq!(m::FN_FIT_ELLIPSIS, 0x6f2a_2540);
    assert_eq!(m::STORM_ORDINAL_501_VA, 0x6f12_0634);
    assert_eq!(m::STORM_ORDINAL_503_VA, 0x6f12_063a);
    assert_eq!(m::STORM_ORDINAL_578_VA, 0x6f12_05d4);
    assert_eq!(m::STORM_ORDINAL_506_VA, 0x6f12_06e2);
    // 行/截断/标签缓冲 cap（R1 每站 0x40）。
    assert_eq!(m::GAME_LIST_ROW_CAP, 0x40);
}

/// `game_list_row_text` 七站序（静态钉级——整函数无执行台向量，只有 §R1/R3
/// 静态站序；行为表按站序机械合成）。
#[test]
fn a03_game_list_row_text_station_order() {
    use war3::glue::lansession::lmjoin_sel_e0331::{
        game_list_row_text, ADV_FLAG_OBSERVERS, ADV_FLAG_REFEREES,
    };

    // 测宽闭包记录形：adv = 0.03/字；measure 恒 0 ⇒ max_w=0.3375−0。
    let adv = |_: char| 0.03f32;
    let measure_calls: std::cell::RefCell<Vec<(Vec<u8>, f32)>> =
        std::cell::RefCell::new(Vec::new());
    let measure = |b: &[u8], fh: f32| {
        measure_calls.borrow_mut().push((b.to_vec(), fh));
        0.0f32
    };

    // 键选序：obs 位优先于 ref 位（FUN_6f2c6c20 先于 FUN_6f2e0990）。
    let row = game_list_row_text(
        "AncientIsle",
        3,
        8,
        ADV_FLAG_OBSERVERS | ADV_FLAG_REFEREES,
        "OBSERVERS",
        "REFEREES",
        &measure,
        0.012,
        &adv,
    );
    let row = String::from_utf8(row).unwrap();
    assert_eq!(
        row, "AncientIsle |CFFFED312(3/8)OBSERVERS|R",
        "行文本＝局名＋金色码包裹 (cur/max)观察者标签（两谓词全真取观察者）"
    );
    // 测宽站序：Storm!#506 strlen(buf2)→FUN_6f17fb90(&buf2,len,f,out)——闭包
    // 输入＝格式化后的 buf2 与 font_h（站 3 先于站 4 截断）。
    let first_calls = measure_calls.borrow().clone();
    assert_eq!(first_calls.len(), 1, "测宽恰一站");
    assert_eq!(first_calls[0].0, b"(3/8)OBSERVERS".to_vec(), "buf2 形");
    assert_eq!(first_calls[0].1, 0.012, "font_h=[ebp+0x10] 直通");

    // 只 ref 位 → 裁判标签。
    let row = game_list_row_text(
        "AncientIsle",
        3,
        8,
        ADV_FLAG_REFEREES,
        "OBSERVERS",
        "REFEREES",
        &measure,
        0.012,
        &adv,
    );
    assert_eq!(
        String::from_utf8(row).unwrap(),
        "AncientIsle |CFFFED312(3/8)REFEREES|R"
    );

    // 两假 → 空串回落（cmove ''）→ 标签空 ⇒ "(3/8)"。
    let row = game_list_row_text(
        "AncientIsle",
        3,
        8,
        0,
        "OBSERVERS",
        "REFEREES",
        &measure,
        0.012,
        &adv,
    );
    assert_eq!(
        String::from_utf8(row).unwrap(),
        "AncientIsle |CFFFED312(3/8)|R",
        "两假回落空标签"
    );
}

/// 截断支与 cap 行为（静态钉级：FUN_6f2a2540=Q11 既有承载＋#501/#503 界面）。
#[test]
fn a04_row_text_truncation_and_cap() {
    use war3::glue::lansession::lmjoin_sel_e0331::{game_list_row_text, ADV_FLAG_OBSERVERS};

    // 测宽耗尽（max_w 负）⇒ fit_chars==0 ⇒ 空截断名 ⇒ 行＝空首段＋色码段
    // （R1.trunc「fit_chars==0→空列」——七站线性序无早退站，标签段照走）。
    let adv = |_: char| 1.0f32;
    let measure = |_: &[u8], _| 1.0f32;
    let row = game_list_row_text(
        "AncientIsle",
        3,
        8,
        ADV_FLAG_OBSERVERS,
        "OBSERVERS",
        "REFEREES",
        &measure,
        0.012,
        &adv,
    );
    assert_eq!(
        String::from_utf8(row).unwrap(),
        " |CFFFED312(3/8)OBSERVERS|R",
        "空截断名＝空列；七站线性序继续列装"
    );

    // 局名超 cap−1 ⇒ #501 cap−1 截断；截断名占满 0x3f ⇒ 后续 #503 三站
    // 无 NUL 可接（cap 内扫描越出）＝追加全无余量——原版同果（R5.503_cat_nonul
    // 语义：不拷贝、仅守卫 NUL）。
    let adv = |_: char| 0.001f32;
    let measure = |_: &[u8], _| 0.0f32;
    let long_name = "abcdefghijklmnopqrstuvwxyz".repeat(4); // 104 字节
    let row = game_list_row_text(
        &long_name,
        1,
        2,
        ADV_FLAG_OBSERVERS,
        "OBSERVERS",
        "REFEREES",
        &measure,
        0.012,
        &adv,
    );
    assert!(row.len() <= 0x40, "行文本受 cap 0x40 界");
    assert_eq!(&row[..3], b"abc", "覆写起点＝截断局名前缀");
    assert_eq!(
        row.len(),
        0x3f,
        "局名占满 cap−1 ⇒ 色码段无追加余量（#503 无 NUL 便不拷贝）"
    );
    assert!(!row.ends_with(b"|R"), "追加上限被局名前缀耗尽");
}

// ─────────────────────────
// (b) 屏 21 槽3 转发体＋TeamSetup/PlayerSlot 跳表锚表（E-0273 增补；静态钉级）
// ─────────────────────────

/// §T1/T4 转发体分派表＋次表四槽（锚常量机械解析自摘要逐行）。
#[test]
fn b01_screen21_slot3_forward_pins() {
    use war3::glue::teamsetup::screen21_forward::{
        screen21_slot3_forward, Screen21Slot3Outcome, FN_SCREEN21_SLOT3_FORWARD, SCREEN21_SLOT3_JT,
        SCREEN21_VT, SCREEN21_VT_SECONDARY_SLOTS,
    };
    let s = load_summary_lf(SUMMARY_TEAMSETUP);
    assert_eq!(
        summary_sha256_lf(SUMMARY_TEAMSETUP),
        SUMMARY_TEAMSETUP_SHA256_LF
    );
    assert_eq!(FN_SCREEN21_SLOT3_FORWARD, 0x6f29_6640);
    assert_eq!(SCREEN21_SLOT3_JT, 0x6f29_66b0);
    let _ = SCREEN21_VT;
    // §T4 次表逐槽（机械解析每行 `＝0x…`）。
    assert_eq!(
        hex_bits_after(line_with(&s, "T4.slot19"), "＝"),
        SCREEN21_VT_SECONDARY_SLOTS[0].1
    );
    assert_eq!(
        hex_bits_after(line_with(&s, "T4.slot68："), "＝"),
        SCREEN21_VT_SECONDARY_SLOTS[1].1
    );
    assert_eq!(
        hex_bits_after(line_with(&s, "T4.slot69"), "＝"),
        SCREEN21_VT_SECONDARY_SLOTS[2].1
    );
    assert_eq!(
        hex_bits_after(line_with(&s, "T4.slot70"), "＝"),
        SCREEN21_VT_SECONDARY_SLOTS[3].1
    );
    // 分派表逐 case（§T1.jt：c0→[vt+0x110]/c1→返1/c2→返0/c3→0x114/c4→0x118/c5→0x4c）。
    assert_eq!(
        screen21_slot3_forward(false, 0),
        Screen21Slot3Outcome::SwallowedByGate,
        "可见门==0→返 1 吞"
    );
    assert_eq!(
        screen21_slot3_forward(true, 0),
        Screen21Slot3Outcome::CallSlot68
    );
    assert_eq!(
        screen21_slot3_forward(true, 1),
        Screen21Slot3Outcome::Return1
    );
    assert_eq!(
        screen21_slot3_forward(true, 2),
        Screen21Slot3Outcome::Return0
    );
    assert_eq!(
        screen21_slot3_forward(true, 3),
        Screen21Slot3Outcome::CallSlotWithThis { slot: 0x114 },
        "(ecx=this,栈参=this) 双传形"
    );
    assert_eq!(
        screen21_slot3_forward(true, 4),
        Screen21Slot3Outcome::CallSlotWithThis { slot: 0x118 }
    );
    assert_eq!(
        screen21_slot3_forward(true, 5),
        Screen21Slot3Outcome::CallSlotWithThis { slot: 0x4c }
    );
    assert_eq!(
        screen21_slot3_forward(true, 6),
        Screen21Slot3Outcome::DefaultReturn0,
        ">5→返 0"
    );
    assert_eq!(
        screen21_slot3_forward(true, 9),
        Screen21Slot3Outcome::DefaultReturn0
    );
}

/// §T2/T3/T5 跳表 handler 表序＋内层映射（逐项值机械解析自摘要行）。
#[test]
fn b02_teamsetup_playerslot_jt_pins() {
    use war3::glue::teamsetup::screen21_forward::{
        linear_find_row_8b, FN_LINEAR_FIND_SELECT, FN_TEAMSETUP_SLOT3_DISPATCH,
        LINEAR_FIND_HIT_STATIONS, PLAYERSLOT_SLOT3_DEFAULT_TAIL, PLAYERSLOT_SLOT3_HANDLERS,
        PLAYERSLOT_SLOT3_JT, PS_DIALOG_FACTORY_ECX, PS_DIALOG_FACTORY_EVENT, PS_RACE_CODES,
        PS_RACE_JT, PS_TIER_JT, PS_TIER_VALUES, TEAMSETUP_SLOT3_FALLBACK_EXIT,
        TEAMSETUP_SLOT3_HANDLERS, TEAMSETUP_SLOT3_JT,
    };
    let s = load_summary_lf(SUMMARY_TEAMSETUP);

    assert_eq!(FN_TEAMSETUP_SLOT3_DISPATCH, 0x6f29_6bb0);
    assert_eq!(TEAMSETUP_SLOT3_JT, 0x6f29_6c70);
    assert_eq!(
        TEAMSETUP_SLOT3_FALLBACK_EXIT, 0x6f29_6c65,
        "case0xa/越界共用出口"
    );
    assert_eq!(FN_LINEAR_FIND_SELECT, 0x6f29_6df0);
    // §T2.arms handler 表序：`逐项：296ce0/…/296df0`。
    let line = line_with(&s, "T2.arms");
    let seg = &line[line.find("逐项：").expect("arms key") + "逐项：".len()..];
    let seg = &seg[..seg.find('）').expect("arms end")];
    let parsed: Vec<u32> = seg
        .split('/')
        .map(|t| 0x6f00_0000 + u32::from_str_radix(t, 16).expect("hex arm"))
        .collect();
    assert_eq!(parsed, TEAMSETUP_SLOT3_HANDLERS);

    // §T3 PlayerSlot：跳表 handler 表＋default 尾跳。
    assert_eq!(PLAYERSLOT_SLOT3_JT, 0x6f29_6b34);
    assert_eq!(PLAYERSLOT_SLOT3_DEFAULT_TAIL, 0x6f09_b470);
    let line = line_with(&s, "T3.jt");
    let seg = &line[line.find("＝").expect("ps key") + "＝".len()..];
    let parsed: Vec<u32> = seg
        .split('/')
        .map(|t| {
            let h = t.split('→').nth(1).expect("ps arm");
            0x6f00_0000 + u32::from_str_radix(h, 16).expect("hex ps arm")
        })
        .collect();
    assert_eq!(parsed, PLAYERSLOT_SLOT3_HANDLERS);

    // §T5 内层映射：race {1,2,8,4}（idx1..4）、tier {0x5a,0x50,0x46,0x3c}。
    let line = line_with(&s, "T5.race_vals");
    let seg = &line[line.find("esi={").expect("race key") + "esi={".len()..];
    let seg = &seg[..seg.find('}').expect("race end")];
    let parsed: Vec<u32> = seg
        .split(',')
        .map(|t| t.parse::<u32>().expect("race dec"))
        .collect();
    assert_eq!(parsed, PS_RACE_CODES);
    assert_eq!(PS_RACE_JT, 0x6f29_85f0);
    let line = line_with(&s, "T5.tier_vals");
    let seg = &line[line.find("esi={").expect("tier key") + "esi={".len()..];
    let seg = &seg[..seg.find('}').expect("tier end")];
    let parsed: Vec<u32> = seg
        .split(',')
        .map(|t| u32::from_str_radix(t.trim_start_matches("0x"), 16).expect("tier hex"))
        .collect();
    assert_eq!(parsed, PS_TIER_VALUES);
    assert_eq!(PS_TIER_JT, 0x6f29_6dd8);
    // §T5.factory：事件 0x2422＋ecx=0x6f979d28。
    assert_eq!(
        PS_DIALOG_FACTORY_EVENT,
        hex_bits_after(line_with(&s, "T5.factory"), "事件 ")
    );
    assert_eq!(
        PS_DIALOG_FACTORY_ECX,
        hex_bits_after(line_with(&s, "T5.factory"), "ecx=")
    );

    // §T6 末条 case0xb 线性查行环：命中站记录（行内 `→FUN_6f2917f0()＋FUN_6f28ccb0`
    // ——无 0x 前缀，raw hex 逐个取 8 位）＋纯核形。
    let line = line_with(&s, "T6.FUN_6f296df0");
    let st1 = &line[line.find("→FUN_").expect("st1 key") + "→FUN_".len()..];
    let st2 = &line[line.find("＋FUN_").expect("st2 key") + "＋FUN_".len()..];
    assert_eq!(
        LINEAR_FIND_HIT_STATIONS,
        (
            u32::from_str_radix(&st1[..8], 16).expect("hex st1"),
            u32::from_str_radix(&st2[..8], 16).expect("hex st2")
        )
    );
    assert_eq!(linear_find_row_8b(&[3, 5, 7], 5), Some(1), "命中→序号");
    assert_eq!(linear_find_row_8b(&[3, 5, 7], 8), None, "miss 纯返→无记录");
    assert_eq!(linear_find_row_8b(&[], 1), None);
}

/// §T6 行域写站四条 × SlotDomain 对拍（门与特值：0xc 上限／写原值+索引门／
/// 0x64 尾跳／0xff 特值位；域标签 M6 正名＝+0x18c 色（FUN_6f29c260 颜色
/// setter）/+0x198 下载进度（FUN_6f29c5d0）——E-0287 增补 M 勘误候选③
/// 定谳消费，2026-12-16 TEAMSETUP-BIND-W）。
#[test]
fn b04_row_domain_write_stations() {
    use war3::glue::teamsetup::screen21_forward::PROGRESS_FF_GETSTR_KEY;
    let s = load_summary_lf(SUMMARY_TEAMSETUP);
    // 四站行逐行 contains 门形（摘要行原样）。
    assert!(line_with(&s, "T6.c260").contains("[row+0x18c]=arg"));
    let cd20 = line_with(&s, "T6.cd20");
    assert!(cd20.contains("[row+0x188]=arg") && cd20.contains("~0x40"));
    let c670 = line_with(&s, "T6.c670");
    assert!(c670.contains("[row+0x194]=arg") && c670.contains("0x64"));
    let c5d0 = line_with(&s, "T6.c5d0");
    assert!(c5d0.contains("[row+0x198]=arg") && c5d0.contains("0xff"));

    let mut d = war3::glue::teamsetup::SlotDomain::default();
    assert!(
        d.set_color(11),
        "颜色 setter <0xc 界（M6 正名，域同 set_team 旧承载）"
    );
    assert!(!d.set_color(12), "0xc 界门（12 拒绝）");
    assert!(d.set_race(0x41), "写 arg 原值（0x40 位保留）＋索引门过");
    assert_eq!(d.race, 0x41);
    assert!(d.set_handicap(0x64), "==0x64→尾跳刷新位");
    assert!(!d.set_handicap(90), "非 0x64 无刷新位");
    assert_eq!(d.handicap, 90, "写总是发生（先写后门）");
    assert!(
        d.set_progress(0xff),
        "==0xff→特值取串位（M6 取串键 0x6f979cfc）"
    );
    assert!(!d.set_progress(3));
    assert_eq!(d.progress, 3);
    assert_eq!(
        PROGRESS_FF_GETSTR_KEY, 0x6f97_9cfc,
        "0xff 取串键（M6 正名）"
    );
}

// ─────────────────────────
// (c) 文本帧小件四项（E-0334 增补 Q6；静态钉级）
// ─────────────────────────

/// §X1 SetText 负锚＋ctor 三子帧槽站（builders 常量机械解析自摘要行）。
#[test]
fn c01_settext_no254_and_ctor_slots() {
    use war3::glue::builders::{
        TEXTFRAME_CTOR_SLOT250_STATION, TEXTFRAME_CTOR_SLOT254_STATION,
        TEXTFRAME_CTOR_SLOT258_STATION, TEXTFRAME_CTOR_VT, TEXTFRAME_FRAMED_CTOR,
        TEXTFRAME_SET_TEXT_SHA256, TEXT_OFF_SUBFRAME_254,
    };
    let s = load_summary_lf(SUMMARY_MISC);
    assert_eq!(summary_sha256_lf(SUMMARY_MISC), SUMMARY_MISC_SHA256_LF);
    assert_eq!(
        TEXTFRAME_SET_TEXT_SHA256,
        line_with(&s, "X1.body")
            .split("sha256=")
            .nth(1)
            .expect("sha")
            .split('（')
            .next()
            .unwrap()
    );
    // 旁路站/三子帧槽站/vt 机械解析（§X1.bypass/vt/siblings）。
    let line = line_with(&s, "X1.bypass");
    assert_eq!(
        hex_bits_after(line, "旁路站 "),
        TEXTFRAME_CTOR_SLOT254_STATION,
        "mov [esi+0x254],eax@0x6f0ae404"
    );
    assert_eq!(
        hex_bits_after(line_with(&s, "X1.vt"), "＝mov [esi],"),
        TEXTFRAME_CTOR_VT
    );
    let line = line_with(&s, "X1.siblings");
    assert_eq!(
        hex_bits_after(line, "＝+0x250（"),
        TEXTFRAME_CTOR_SLOT250_STATION
    );
    assert_eq!(
        hex_bits_after(line, "、+0x254（"),
        TEXTFRAME_CTOR_SLOT254_STATION
    );
    assert_eq!(
        hex_bits_after(line, "、+0x258（"),
        TEXTFRAME_CTOR_SLOT258_STATION
    );
    assert_eq!(TEXTFRAME_FRAMED_CTOR, 0x6f0a_e290);
    assert_eq!(TEXT_OFF_SUBFRAME_254, 0x254);
}

/// §X2 apply[15] 两色支（锚常量机械解析＋打包链/装配序枚举承载行为）。
#[test]
fn c02_apply15_colour_block() {
    use war3::fdf::fields::listboxitem_apply::{
        apply15_colours, apply15_pack, ColourShiftMap, APPLY15_CHANNELS_244,
        APPLY15_DIRTY_STATIONS, APPLY15_GATE244_STATION, APPLY15_GATE_FLAG_OFF,
        APPLY15_SCALE_255_VA, APPLY15_TABLE_SLOT, APPLY15_WRITE240_STATION,
        APPLY15_WRITE244_STATION, APPLY_TABLE, FN_APPLY15,
    };
    let s = load_summary_lf(SUMMARY_MISC);
    assert_eq!(FN_APPLY15, 0x6f09_3ef0);
    // 表槽与唯一性（§X3.solo_6f093ef0：全文件恰 1 次 dword；idx=15）。
    let solo = line_with(&s, "X3.solo_6f093ef0");
    assert!(solo.contains("恰 1 次 dword") && solo.contains("idx=15"));
    assert_eq!(APPLY_TABLE, 0x6f95_a4a0);
    assert_eq!(APPLY15_TABLE_SLOT, 15);
    // 门站/写站/脏站/乘数/通道序（§X2.gate244/chan244/dirty/scale 行解析）。
    assert_eq!(
        hex_bits_after(line_with(&s, "X2.gate244"), "＝test byte [esi+"),
        APPLY15_GATE_FLAG_OFF
    );
    let line = line_with(&s, "X2.chan244");
    assert!(line.contains("+0x20c/+0x210/+0x214/+0x218"));
    assert_eq!(APPLY15_CHANNELS_244, [0x20c, 0x210, 0x214, 0x218]);
    assert_eq!(
        hex_bits_after(line, "）→"),
        APPLY15_WRITE244_STATION,
        "mov [edi+0x244],eax 站"
    );
    assert_eq!(
        hex_bits_after(line_with(&s, "X2.dirty"), "脏站（"),
        APPLY15_DIRTY_STATIONS[0]
    );
    let dline = line_with(&s, "X2.dirty");
    let seg = dline.split("/0x").nth(1).expect("dirty2 key");
    let end = seg
        .find(|c: char| !c.is_ascii_hexdigit())
        .unwrap_or(seg.len());
    assert_eq!(
        u32::from_str_radix(&seg[..end], 16).expect("hex"),
        APPLY15_DIRTY_STATIONS[1]
    );
    assert_eq!(
        hex_bits_after(line_with(&s, "X2.scale"), "打包乘数 "),
        APPLY15_SCALE_255_VA,
        "0x6f956ab0＝255.0f"
    );
    assert_eq!(APPLY15_WRITE240_STATION, 0x6f09_3f75);
    assert_eq!(APPLY15_GATE244_STATION, 0x6f09_3f8b);

    // 打包链/装配序枚举承载（静态钉级：读取序钉、shl 映射显式输入）。
    let map = ColourShiftMap {
        shift0: 24,
        shift1: 16,
        shift2: 8,
        shift3: 0,
    };
    let mut i240 = None;
    let mut i244 = None;
    let c240 = [0.0; 4];
    let c244 = [0.0, 0.0, 0.0, 1.0];
    let (r240, r244, dirty) = apply15_colours(3, &c240, &c244, &map, &mut i240, &mut i244);
    assert!(r240 && r244 && dirty == 2, "两支门各自独立判＋各随一脏站");
    assert_eq!(i240, Some(0));
    assert_eq!(i244, Some(0xff), "通道 3→shl 0 位（map 形）");
    assert_eq!(apply15_pack(&[1.0, 0.0, 0.0, 0.0], &map), 0xff00_0000);
}

/// §X3 apply[23] 体序与两写站（锚常量机械解析＋纯核行为）。
#[test]
fn c03_apply23_colour_channels() {
    use war3::fdf::fields::listboxitem_apply::{
        apply23_colour_channels, APPLY23_DEF_TARGETS, APPLY23_GATE_FLAG_OFF, APPLY23_SUB_OBJECTS,
        APPLY23_TABLE_SLOT, APPLY23_WRITE1_STATION, APPLY23_WRITE2_STATION,
        APPLY_DISPATCH_IDX_STATION, APPLY_DISPATCH_TBL_STATION, FN_APPLY23, FN_APPLY23_BASE,
        FN_APPLY_DISPATCHER,
    };
    let s = load_summary_lf(SUMMARY_MISC);
    assert_eq!(FN_APPLY23, 0x6f09_47a0);
    assert_eq!(APPLY23_TABLE_SLOT, 23);
    assert_eq!(FN_APPLY23_BASE, 0x6f09_2c50);
    assert_eq!(FN_APPLY_DISPATCHER, 0x6f09_5a50);
    assert_eq!(APPLY_DISPATCH_IDX_STATION, 0x6f09_5a60);
    {
        let line = line_with(&s, "X3.idxtbl");
        assert!(
            line.contains("mov eax,[esi+0x2c]") && line.contains("[eax*4+0x6f95a4a0]"),
            "分派器索引站/取表站形"
        );
        assert_eq!(APPLY_DISPATCH_TBL_STATION, 0x6f09_5a63);
    }
    // §X3.a23_writes 两写站（`＝[arg+0x214]`／`[arg+0x20c]` 行解析）。
    let line = line_with(&s, "X3.a23_writes");
    assert!(line.contains("[arg+0x214]=[this+0x1b0]") && line.contains("bit1"));
    assert!(line.contains("[arg+0x20c]=[this+0x1b4]") && line.contains("bit2"));
    // 站址＝探针字节钉（摘要行只钉写式与门位——站址自探针源机械解析，
    // probe_e0334c_menu_ev3_misc.py X3.a23_writes 的 bb(…,0x6F094809/0x6F094825,…)）。
    // 探针字节钉跨两行（chk 第二参数多行 and 链）——全文搜两个站址 token。
    let probe = load_summary_lf(PROBE_MISC);
    assert!(
        probe.contains("bb(data, secs, 0x6F094809, 6)"),
        "0x6f094809 站在探针钉"
    );
    assert!(
        probe.contains("bb(data, secs, 0x6F094825, 6)"),
        "0x6f094825 站在探针钉"
    );
    assert_eq!(APPLY23_GATE_FLAG_OFF, 0x1b8);
    assert_eq!(APPLY23_SUB_OBJECTS, [0x1a8, 0x1ac]);
    assert_eq!(APPLY23_DEF_TARGETS, [0x214, 0x20c]);
    // 纯核体序。
    let (fwd, writes) = apply23_colour_channels([true, true], 2 | 4, 0x33, 0x44);
    assert_eq!(
        fwd,
        vec![0x1a8, 0x1ac],
        "两子对象透传（载荷 def+0x204/+0x208）"
    );
    assert_eq!(
        writes[0],
        (APPLY23_WRITE1_STATION, 0x214, 0x33),
        "bit1 写 +0x214"
    );
    assert_eq!(
        writes[1],
        (APPLY23_WRITE2_STATION, 0x20c, 0x44),
        "bit2 写 +0x20c"
    );
}

/// §X4 谓词体四步短路序（键选择/管理器门/键在场/尾布尔——模块内单测已覆盖，
/// 此处钉锚常量与摘要行）。
#[test]
fn c04_predicate_6f0e2ac0_pins() {
    use war3::fdf::fields::listboxitem_apply::FN_PREDICATE_6F0E2AC0;
    let s = load_summary_lf(SUMMARY_MISC);
    assert_eq!(FN_PREDICATE_6F0E2AC0, 0x6f0e_2ac0);
    // 键选择值（§X4.keysel：arg≠0→0xaa、arg==0→0xa8）。
    let line = line_with(&s, "X4.keysel");
    assert!(line.contains("≠0→0xaa") && line.contains("==0→0xa8"));
    assert_eq!(hex_bits_after(line, "cmovne eax,ecx（arg≠0→"), 0xaa);
    // 管理器门与尾布尔行。
    assert!(line_with(&s, "X4.mgr").contains("==0→返 0"));
    assert!(line_with(&s, "X4.pred").contains("neg/sbb/inc"));
    assert!(line_with(&s, "X4.exist").contains("键已在场即假"));
}
