//! E-0146 证据检查：输入链门禁面（字符验证器/TAB 方向推进/三态取值器）纯逻辑
//! + Game.dll 活档互证。
//!
//! 期望值取自 docs/evidence/e0146.md 事实①-⑥、E-0072 勘误定案（掩码位表）与
//! E-0087 raw（分发器落穿），不从实现输出倒推。语料缺失/活档字节不符=红。

mod common;

use common::sha256;
use std::path::Path;
use war3::pe::PeImage;
use war3::rtti;
use war3::window::input::{
    anchor, char_allowed, char_class, focus_gate_matches, tab_next_index, HwndSource,
};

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

/// ① 字符类别验证器：每掩码位类别边界表驱动（E-0072 勘误定案掩码位全表）。
#[test]
fn char_validator_class_boundaries() {
    // 控制字符静默放行（ch<0x20，不经掩码）——含 0x00 与 0x1f 边界
    for ch in [0x00u8, 0x01, 0x08, 0x1b, 0x1f] {
        assert!(char_allowed(0, ch), "控制字符 0x{ch:02x} 放行（零掩码）");
    }
    // 字母位：a/z/A/Z 命中；非字母不命中
    let m = char_class::LETTERS;
    for ch in [b'a', b'z', b'A', b'Z'] {
        assert!(char_allowed(m, ch), "字母 0x{ch:02x}");
    }
    for ch in [b'0', b'9', b'+', b'.', b' ', b'_', 0x7f] {
        assert!(!char_allowed(m, ch), "非字母 0x{ch:02x} 在纯字母掩码下拒绝");
    }
    // 数字位
    let m = char_class::DIGITS;
    assert!(char_allowed(m, b'0') && char_allowed(m, b'9'));
    assert!(!char_allowed(m, b'a') && !char_allowed(m, b'/'));
    // 符号位：恰 '+'/'-'
    let m = char_class::SIGN;
    assert!(char_allowed(m, b'+') && char_allowed(m, b'-'));
    assert!(!char_allowed(m, b'*') && !char_allowed(m, b'.'));
    // 句点位：恰 '.'
    let m = char_class::DOT;
    assert!(char_allowed(m, b'.'));
    assert!(!char_allowed(m, b','));
    // 空格位：0x20（非控制字符路径——0x20 不走 ch<0x20 放行）
    let m = char_class::SPACE;
    assert!(char_allowed(m, b' '));
    assert!(!char_allowed(0, b' '), "空格需 SPACE 位");
    // 下划线位：恰 '_'
    let m = char_class::UNDERSCORE;
    assert!(char_allowed(m, b'_'));
    assert!(!char_allowed(m, b'-'));
    // 高位位：>= 0x7f
    let m = char_class::HIGH;
    assert!(char_allowed(m, 0x7f) && char_allowed(m, 0x80) && char_allowed(m, 0xff));
    assert!(!char_allowed(m, 0x7e));
    // 组合掩码：字母+数字+'.'（数值输入框形态）
    let num = char_class::LETTERS | char_class::DIGITS | char_class::DOT | char_class::SIGN;
    for ch in [b'x', b'9', b'.', b'-'] {
        assert!(char_allowed(num, ch));
    }
    assert!(!char_allowed(num, b' ') && !char_allowed(num, b'_'));
    // 零掩码：一切可打印字符拒绝（控制仍放行）
    for ch in [b'a', b'0', b' ', 0x7f] {
        assert!(!char_allowed(0, ch));
    }
}

/// ② TAB 方向推进穷举（E-0146 事实③：非 Ctrl+1/Ctrl−1/负回绕末/越界回 0）。
#[test]
fn tab_direction_exhaustive() {
    // count=1：两方向恒回 0（0-1<0→0；0+1>=1→0）
    assert_eq!(tab_next_index(0, 1, false), 0);
    assert_eq!(tab_next_index(0, 1, true), 0);
    // count=2：前进 0→1→0；后退 0→1（回绕）→1→0
    assert_eq!(tab_next_index(0, 2, false), 1);
    assert_eq!(tab_next_index(1, 2, false), 0);
    assert_eq!(tab_next_index(0, 2, true), 1);
    assert_eq!(tab_next_index(1, 2, true), 0);
    // count=5 全域
    for cur in 0..5 {
        let fwd = tab_next_index(cur, 5, false);
        let back = tab_next_index(cur, 5, true);
        assert_eq!(fwd, (cur + 1) % 5, "前进=环形 +1（cur={cur}）");
        assert_eq!(back, (cur + 4) % 5, "后退=环形 −1（cur={cur}）");
    }
    // 大计数环绕：末位前进回 0、首位后退到末
    assert_eq!(tab_next_index(99, 100, false), 0);
    assert_eq!(tab_next_index(0, 100, true), 99);
    // 逐轮遍历：前进 5 步恰好覆盖 1..=5 各一次（第 6 步回 0）
    let mut seen = vec![false; 6];
    let mut idx = 0;
    for _ in 0..5 {
        idx = tab_next_index(idx, 6, false);
        assert!(!seen[idx as usize], "索引 {idx} 重复（不重）");
        seen[idx as usize] = true;
    }
    assert!(
        seen[1..].iter().all(|&v| v) && !seen[0],
        "五步覆盖 1..=5 不重不漏"
    );
}

/// ③ 三态取值器与焦点门（E-0146 事实④：sel2=GetForegroundWindow）。
#[test]
fn hwnd_source_selectors_and_focus_gate() {
    assert_eq!(HwndSource::Global.selector(), 0);
    assert_eq!(HwndSource::Active.selector(), 1);
    assert_eq!(HwndSource::Foreground.selector(), 2);
    assert!(focus_gate_matches(0x1234_5678, 0x1234_5678));
    assert!(!focus_gate_matches(0x1234_5678, 0x8765_4321));
}

/// ④ 活档互证：FUN 锚全落 .text + 三态全局锚非代码 + COs 槽19 五值 +
/// 0x110f 唯一 push 前缀字节。
#[test]
fn anchors_live_in_game_dll() {
    let path = Path::new(GAME_DLL);
    assert!(path.exists(), "缺基准目标 Game.dll");
    let data = std::fs::read(path).expect("Game.dll 读取失败");
    assert_eq!(
        hex(&sha256(&data)),
        GAME_DLL_SHA256,
        "Game.dll 哈希与登记不符"
    );
    let image = PeImage::parse(&data).expect("PE 头解析失败");

    let fns: [(u32, &str); 15] = [
        (anchor::UI_DISPATCHER, "UI_DISPATCHER"),
        (anchor::HWND_RESOLVER, "HWND_RESOLVER"),
        (anchor::CHAR_VALIDATOR, "CHAR_VALIDATOR"),
        (anchor::TYPE4_GATE, "TYPE4_GATE"),
        (anchor::TYPEA_GATE, "TYPEA_GATE"),
        (anchor::TYPEA_ENABLE_PROBE, "TYPEA_ENABLE_PROBE"),
        (anchor::BEEP_DENY, "BEEP_DENY"),
        (anchor::MODIFIER_PROBE, "MODIFIER_PROBE"),
        (anchor::TAB_DIRECTION, "TAB_DIRECTION"),
        (anchor::TAB_CYCLE, "TAB_CYCLE"),
        (anchor::FOCUS_QUERY, "FOCUS_QUERY"),
        (anchor::FOCUS_RESOLVER, "FOCUS_RESOLVER"),
        (anchor::HWND_SOURCE, "HWND_SOURCE"),
        (anchor::ESC_HANDLER, "ESC_HANDLER"),
        (anchor::INDEX_COUNT, "INDEX_COUNT"),
    ];
    for (va, name) in fns {
        assert!(rtti::is_code(&image, va), "{name} 0x{va:08x} 不在 .text");
    }

    // 三态取值器 sel0 全局锚：段虚拟范围内（.data 未初始化尾部=BSS 运行期分配区，
    // 文件无映射是 PE 正常语义——同 E-0129 LISTENER_3D 配方）且非 .text。
    let g = anchor::GLOBAL_HWND;
    let grva = image.va_to_rva(g).expect("GLOBAL_HWND VA 换算失败");
    let in_virtual = image.sections().iter().any(|s| {
        grva >= s.virtual_address
            && grva
                < s.virtual_address
                    .saturating_add(s.virtual_size.max(s.raw_size))
    });
    assert!(in_virtual, "GLOBAL_HWND 不在映像段虚拟范围");
    assert!(!rtti::is_code(&image, g), "GLOBAL_HWND 不应落 .text");

    // COs 槽19（+0x4c）分裂形态五值（E-0146 事实⑤零桥 dump 复算）
    let cos: [(&str, u32, u32); 5] = [
        ("COsImageButton", 0x6f96_23b0, 0x6f14_8890),
        ("COsStaticText", 0x6f96_242c, 0x6f14_7fa0),
        ("COsTextButton", 0x6f96_27ac, 0x6fa7_3068),
        ("COsStaticBox", 0x6f96_2810, 0x6fa7_30b4),
        ("COsKeyChooser", 0x6f96_2b30, 0x6fa7_32c8),
    ];
    for (cls, vt, expect) in cos {
        let rva = image
            .va_to_rva(vt + 0x4c)
            .unwrap_or_else(|| panic!("{cls} 槽19 不在映射"));
        let got = image
            .read_u32(rva)
            .unwrap_or_else(|| panic!("{cls} 槽19 读不出"));
        assert_eq!(got, expect, "{cls} vt+0x4c");
    }

    // 0x110f 唯一真引用：0x6f149a25 处 push（0x68 前缀 + LE 字面）
    let rva = image
        .va_to_rva(0x6f14_9a24)
        .expect("push 0x110f 点不在映射");
    let bytes = image.read(rva, 5).expect("push 0x110f 读不出");
    assert_eq!(
        bytes,
        [0x68, 0x0f, 0x11, 0x00, 0x00],
        "push 0x110f 字节形态"
    );
}
