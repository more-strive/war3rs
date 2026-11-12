//! E-0166 事实④（C4）消费锚：MainMenu 版本戳串装载显示面（`glue::builders`
//! 追加段）。锚=版本戳串字面值 + SetText 定性事实 + 装载显示链形状，逐条注明
//! `docs/evidence/e0166.md` 事实④ 出处；零桥=对 testdata 基准 Game.dll
//! （sha256 `e04d1716…`，动前核对）做四串字面值定点回验。

use war3::glue::builders::{
    format_version_text, load_version_stamp, text_set_text, TextFace, VersionStampStep,
    MAINMENU_LOGO_FIELD, MAINMENU_VERSION_FIELD, SS_ELAPSED_FIELD, SS_ELAPSED_FMT_STR,
    SS_ELAPSED_FMT_VA, TEXTFRAME_CREATE_WRAPPER, TEXTFRAME_SET_TEXT,
    TEXTFRAME_SET_TEXT_ASSERT_LINE, TEXTFRAME_STATIONS_42, TEXT_OFF_ALIGN, TEXT_OFF_DIRTY,
    TEXT_OFF_FLAGS, TEXT_OFF_INTERN, TEXT_OFF_LEN, TEXT_OFF_PTR, VERSION_ALIGN_VALUE,
    VERSION_ANCHOR_CALL, VERSION_ANCHOR_VA, VERSION_DEAD_DATE_STR, VERSION_DEAD_DATE_VA,
    VERSION_DEAD_TIME_STR, VERSION_DEAD_TIME_VA, VERSION_DISPLAY_GATE_VA, VERSION_FLAGS_VA,
    VERSION_FLAGS_VALUE, VERSION_FORMAT_CALLSITE_HI, VERSION_FORMAT_CALLSITE_LO,
    VERSION_FORMAT_STR, VERSION_FORMAT_VA, VERSION_INT_PARTS, VERSION_TEXT,
};
use war3::pe::PeImage;

// ─────────────────────────
// 零桥基准（沿 glue_textframe_hosts_e0188.rs 口径）
// ─────────────────────────

fn game_dll() -> Vec<u8> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/WarcraftIIIFrozenThrone/Game.dll");
    let bin = std::fs::read(&p).expect("读 testdata 基准 Game.dll（语料缺失=红）");
    // 身份门：E-0166 详情档头 Game.dll sha256 e04d1716…（101 份 raw 逐份钉哈希同源）。
    let h = sha256_hex(&bin);
    assert!(
        h.starts_with("e04d1716603c075e"),
        "Game.dll 身份不符（动前核哈希）：{h}"
    );
    bin
}

fn sha256_hex(data: &[u8]) -> String {
    // 自足 SHA-256（FIPS 180-4）——沿 mpq_effective_e0130 口径。
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let bitlen = (data.len() as u64) * 8;
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bitlen.to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes(chunk[i * 4..i * 4 + 4].try_into().unwrap());
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (i, v) in h.iter_mut().enumerate() {
            *v = v.wrapping_add([a, b, c, d, e, f, g, hh][i]);
        }
    }
    h.iter().map(|v| format!("{v:08x}")).collect()
}

fn cstr_at(bin: &[u8], pe: &PeImage, va: u32) -> String {
    let off = pe
        .va_to_rva(va)
        .and_then(|r| pe.rva_to_offset(r))
        .expect("VA→文件偏移") as usize;
    let end = bin[off..].iter().position(|&b| b == 0).expect("NUL 终止串");
    String::from_utf8(bin[off..off + end].to_vec()).expect("ASCII 串")
}

// ─────────────────────────
// ① 版本戳串字面值（e0166.md 事实④「格式化来源」节）
// ─────────────────────────

/// 事实④：`Ordinal_578(buf,0x100,"%d.%d.%d.%d",1,0x1b,0,0xcc10,
/// "Feb 11 2016","14:40:13")`——运行期文本="1.27.0.52240"；两戳串为压栈
/// 死参（4×%d 不消费）。
#[test]
fn version_stamp_literal_and_parts() {
    assert_eq!(VERSION_TEXT, "1.27.0.52240");
    assert_eq!(VERSION_INT_PARTS, [1, 0x1b, 0, 0xcc10]);
    assert_eq!(VERSION_FORMAT_STR, "%d.%d.%d.%d");
    // 模型格式化 = 四整数按 fmt 拼接（4×%d 只消费四整数）。
    assert_eq!(format_version_text(), VERSION_TEXT);
    // 死参不进文本（压栈死参，4×%d 不消费）。
    assert!(!VERSION_TEXT.contains(VERSION_DEAD_DATE_STR));
    assert!(!VERSION_TEXT.contains(VERSION_DEAD_TIME_STR));
    // 死参串 VAs（"Feb 11 2016"@0x6f963558；"14:40:13"@0x6f985430）。
    assert_eq!(VERSION_DEAD_DATE_VA, 0x6f96_3558);
    assert_eq!(VERSION_DEAD_TIME_VA, 0x6f98_5430);
    assert_eq!(VERSION_DEAD_DATE_STR, "Feb 11 2016");
    assert_eq!(VERSION_DEAD_TIME_STR, "14:40:13");
    // 格式串 VA 与调用带（fmt@0x6f98543c；@0x6f2be4ac..4d7）。
    assert_eq!(VERSION_FORMAT_VA, 0x6f98_543c);
    assert_eq!(VERSION_FORMAT_CALLSITE_LO, 0x6f2b_e4ac);
    assert_eq!(VERSION_FORMAT_CALLSITE_HI, 0x6f2b_e4d7);
}

// ─────────────────────────
// ② SetText 定性（e0166.md 事实④「存储」节）
// ─────────────────────────

/// 事实④：`FUN_6f0aa130=CTextFrame::SetText`（断言串 "CTextFrame.cpp":0x221；
/// Ordinal_506=len/Ordinal_507=intern/Ordinal_501=strcpy；写帧字段
/// +0x1e4 长/+0x1e8 intern 串/+0x1ec 指针+脏位组 +0x224/+0x22c/+0x230/+0x23c）。
/// 勘误 E-0124/E-0126「窗口标题」定性——文本帧设字，非窗口标题。
#[test]
fn settext_qualification_and_text_face() {
    assert_eq!(TEXTFRAME_SET_TEXT, 0x6f0a_a130);
    assert_eq!(TEXTFRAME_SET_TEXT_ASSERT_LINE, 0x221);
    assert_eq!(TEXT_OFF_LEN, 0x1e4);
    assert_eq!(TEXT_OFF_INTERN, 0x1e8);
    assert_eq!(TEXT_OFF_PTR, 0x1ec);
    assert_eq!(TEXT_OFF_DIRTY, [0x224, 0x22c, 0x230, 0x23c]);
    // 代码建帧初值：文本面空白（FUN_6f0a9560(0) 构造后）。
    let mut face = TextFace::new();
    assert_eq!(
        face,
        TextFace {
            len: 0,
            intern: String::new(),
            ptr_written: false,
            dirty: [false; 4],
        }
    );
    // SetText 写站：len=strlen("1.27.0.52240")=12 → intern → strcpy 指针置位 →
    // 脏位组全置。
    text_set_text(&mut face, VERSION_TEXT);
    assert_eq!(face.len, VERSION_TEXT.len() as u32);
    assert_eq!(face.len, 12);
    assert_eq!(face.intern, "1.27.0.52240");
    assert!(face.ptr_written);
    assert_eq!(face.dirty, [true; 4]);
}

/// 事实④尾（SS 同族消费）：`"%u:%02u:%02u"`@0x6f985bd8（FUN_6f7714c1 秒数
/// h/m/s）→ SetText([this+0x28c]=ScoreScreenElapsedTimeValue)——同 SetText
/// 体两用，佐证文本帧定性。
#[test]
fn ss_sibling_consumption_same_settext() {
    assert_eq!(SS_ELAPSED_FMT_VA, 0x6f98_5bd8);
    assert_eq!(SS_ELAPSED_FMT_STR, "%u:%02u:%02u");
    assert_eq!(SS_ELAPSED_FIELD, 0x28c);
    // 与 fdf::slot55 E-0166 事实③ 表对合：ScoreScreenElapsedTimeValue → +0x28c。
    let ss = war3::fdf::slot55::SCORE_SCREEN_TABLE;
    let row = ss
        .rows
        .iter()
        .flat_map(|r| r.expand())
        .find(|r| r.name == "ScoreScreenElapsedTimeValue")
        .expect("SS 表 ElapsedValue 行");
    assert_eq!(row.field, Some(SS_ELAPSED_FIELD));
}

// ─────────────────────────
// ③ 装载显示链形状（e0166.md 事实④「显示帧」节 + 事实① 尾组）
// ─────────────────────────

/// 事实④：代码建 CTextFrame（FUN_6f0a9560(0)→MainMenu this+0x24c）+锚点
/// FUN_6f0bd8a0(8,this+0xb4,8,0xbc54fdf4≈-0.0082f,0,1)+旗标 FUN_6f0a93e0(8)
/// （OR 进 *(帧+0x1f0)）+对齐 FUN_6f0a9fc0(2)（帧+0x220=2）；与
/// WarCraftIIILogo(this+0x20c) 同受 DAT_6fbe55a8!=0 显示门（vt+0xd0）。
#[test]
fn chain_shape_and_display_gate() {
    // 挂接字段与同门 Logo 字段（事实① 表 CTextFrame 行 +0x24c / Logo 行 +0x20c）。
    assert_eq!(MAINMENU_VERSION_FIELD, 0x24c);
    assert_eq!(MAINMENU_LOGO_FIELD, 0x20c);
    let mm = war3::fdf::slot55::MAIN_MENU_TABLE;
    let expanded: Vec<_> = mm.rows.iter().flat_map(|r| r.expand()).collect();
    let text_row = expanded
        .iter()
        .find(|r| r.name == "CTextFrame(代码建)")
        .expect("MM 表代码建 CTextFrame 行");
    assert_eq!(text_row.field, Some(MAINMENU_VERSION_FIELD));
    let logo_row = expanded
        .iter()
        .find(|r| r.name == "WarCraftIIILogo")
        .expect("MM 表 Logo 行");
    assert_eq!(logo_row.field, Some(MAINMENU_LOGO_FIELD));

    // 锚/旗/对齐三调形原样（未决④：两体字段业务名未证）。
    assert_eq!(VERSION_ANCHOR_VA, 0x6f0b_d8a0);
    assert_eq!(VERSION_ANCHOR_CALL, (8, 0xb4, 8, 0xbc54_fdf4, 0, 1));
    assert_eq!(VERSION_FLAGS_VA, 0x6f0a_93e0);
    assert_eq!(VERSION_FLAGS_VALUE, 8);
    assert_eq!(TEXT_OFF_FLAGS, 0x1f0);
    assert_eq!(VERSION_ALIGN_VALUE, 2);
    assert_eq!(TEXT_OFF_ALIGN, 0x220);
    assert_eq!(VERSION_DISPLAY_GATE_VA, 0x6fb_e55a8);

    // 链形状（门开=7 步含 Show；门关=无 Show 步、装载部分不变）。
    let (face, steps) = load_version_stamp(true);
    assert_eq!(
        steps,
        vec![
            VersionStampStep::Format {
                text: "1.27.0.52240".into()
            },
            VersionStampStep::CreateTextFrame,
            VersionStampStep::SetText,
            VersionStampStep::AnchorAttach,
            VersionStampStep::FlagsOr { value: 8 },
            VersionStampStep::AlignSet { value: 2 },
            VersionStampStep::ShowGatePassed,
        ]
    );
    assert_eq!(face.intern, VERSION_TEXT);
    assert_eq!(face.len, 12);
    let (face0, steps0) = load_version_stamp(false);
    assert!(!steps0.contains(&VersionStampStep::ShowGatePassed));
    assert_eq!(steps0.len(), 6);
    assert_eq!(face0, face, "DAT_6fbe55a8!=0 门只控显示，不控装载");

    // 建帧包装锚与 E-0168 事实⑤ 对合（FUN_6f0a9560=CTextFrame.cpp:0x1bc
    // 0x240B 分配包装——builders 既有段同锚复用）。
    assert_eq!(TEXTFRAME_CREATE_WRAPPER, 0x6f0a_9560);
}

// ─────────────────────────
// ④ 零桥：Game.dll 四串字面值定点回验 + 格式化/建帧地址序
// ─────────────────────────

/// e0166.md 事实④ 四串 VA 定点：fmt@0x6f98543c、死参两串、SS fmt——
/// C 字符串字节全等；格式化调用带（0x6f2be4ac..4d7）在 CMainMenu 槽55
/// FUN_6f2be270 体域内且先于 MM 建帧站 0x6f2be4e0（E-0168 42 站表）。
#[test]
fn zero_bridge_string_anchors_and_station_order() {
    let bin = game_dll();
    let pe = PeImage::parse(&bin).expect("PE 解析");
    assert_eq!(cstr_at(&bin, &pe, VERSION_FORMAT_VA), "%d.%d.%d.%d");
    assert_eq!(cstr_at(&bin, &pe, VERSION_DEAD_DATE_VA), "Feb 11 2016");
    assert_eq!(cstr_at(&bin, &pe, VERSION_DEAD_TIME_VA), "14:40:13");
    assert_eq!(cstr_at(&bin, &pe, SS_ELAPSED_FMT_VA), "%u:%02u:%02u");
    // CMainMenu 槽55 起点（事实①：FUN_6f2be270）≤ 格式化调用带 < MM 建帧站。
    assert!(VERSION_FORMAT_CALLSITE_LO >= 0x6f2b_e270);
    assert!(VERSION_FORMAT_CALLSITE_LO < VERSION_FORMAT_CALLSITE_HI);
    assert!(VERSION_FORMAT_CALLSITE_HI < 0x6f2b_e4e0);
    assert!(TEXTFRAME_STATIONS_42.contains(&0x6f2b_e4e0));
}
