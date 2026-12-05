//! 屏 8 `CLocalMultiplayerJoin` case 4（`0x6f2dbd00`）选中房间联动链纯数据（E-0331 增补 Q8/Q10/Q11）。
//!
//! 体序：体首先清空四件（`FUN_6f2b15c0`：`CMapInfoPane::Clear`／`CAdvancedOptionsDisplay::Clear`／
//! `GameCreatorValue`＋`GameSpeedValue` 置空）→ 取选中条目并解码 statString（无选中或解码失败即早退，
//! 四件保持清空）→ 依次写：
//! - `GameCreatorValue (+0x1d8)`：房主名经截断省略体 `FUN_6f2a2540(creator, font, 值帧宽−标签文本宽,
//!   字高, buf, 0x10)`（无格式串）→ `SetText`；
//! - `GameSpeedValue (+0x1dc)`：`stat+0x31` 经 `FUN_6f2e6350`（与 `FUN_6f2e6440` 同一张 4 键表
//!   [`crate::glue::lansession::game_speed_key`]）查 UI 串 → `SetText`；
//! - `MapInfoPane (+0x1d0)`：常图经 `FUN_6f702cd0(path, 0)` 后缀门后 `SetMapPath(原路径)`（不增删
//!   `Maps\` 前缀）；存档局（`stat+0xa0 & 0x200`）读存档取图路径的支未取证，不在本模块；
//! - `AdvancedOptionsDisplay (+0x1e0)`：`SetFlags(stat+0x34)`（见 [`super::advopt_display`]）。
//!
//! **statString 明文布局（Q10，`FUN_6f842750` 读／`FUN_6f841bf0` 写）**：`[0] u8 speed`、
//! `[1..4] u32 adv_flags`、`[5..6] u16 map_w`、`[7..8] u16 map_h`、`[9..12] u32 map_crc`、
//! `[13..] cstr map_path(cap 0x36)`、`cstr creator(cap 0x10)`、`u8`、可选 20B SHA-1——速度与旗标是
//! **两个独立字段、无位剥离**。`game_type_flags` 不取自 statString（直拷 `GameInfoBlock[+0xb4]`）。

/// `GameCreatorValue` 截断目标缓冲上限（`dst_cap=0x10`；`0x6f2dbe32..0x6f2dbe3d` 调用形）。
pub const GAME_CREATOR_DST_CAP: usize = 0x10;
/// statString 内 `map_path` 的 cstr 缓冲上限（`cap 0x36` → `stat+0x54`）。
pub const STAT_MAP_PATH_CAP: usize = 0x36;
/// statString 内 `creator` 的 cstr 缓冲上限（`cap 0x10` → `stat+0x8a`）。
pub const STAT_CREATOR_CAP: usize = 0x10;
/// 截断支拼接的省略号（`DAT_6f974f6c`）。
pub const ELLIPSIS: &str = "...";
/// 退位环轮数上限（`ebx=0..2`）。
const RETREAT_ROUNDS: usize = 3;

/// cstr 顺序读的缓冲上限语义（`FUN_6f04dcb0(buf, cap)`）：超长按 `cap−1` 字节截断。产品串按 UTF-8
/// 码点边界回落（原版为裸字节拷贝，可能切断多字节序列——边界注记）。
pub fn cstr_capped(s: &str, cap: usize) -> &str {
    if cap == 0 {
        return "";
    }
    if s.len() < cap {
        return s;
    }
    let mut cut = cap - 1;
    while cut > 0 && !s.is_char_boundary(cut) {
        cut -= 1;
    }
    &s[..cut]
}

/// `FUN_6f702cd0(path, 0)` 的后缀门（E-0331 增补 Q8b）：大小写不敏感 `.w3m`，或 TFT 下 `.w3x`。
/// 体其余部分（Storm 开档校验，E-0316「本体沿留」）未取证——本函数只承此后缀判定。
pub fn map_path_accepted(path: &str, tft: bool) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.ends_with(".w3m") || (tft && lower.ends_with(".w3x"))
}

/// 剥 `|cAARRGGBB` 色码（`FUN_6f2a2300`，flags `0x600`；`|r` 不在此列）。
fn strip_color_codes(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'|'
            && i + 10 <= b.len()
            && b[i + 1] == b'c'
            && b[i + 2..i + 10].iter().all(|c| c.is_ascii_hexdigit())
        {
            i += 10;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// `Ordinal_501(dst, src, cap)` 原样拷贝支：整串放得下时不拼省略号。
fn copy_capped(bytes: &[u8], dst_cap: usize) -> String {
    if dst_cap == 0 {
        return String::new();
    }
    if bytes.len() < dst_cap {
        return String::from_utf8_lossy(bytes).into_owned();
    }
    let mut cut = dst_cap - 1;
    while cut > 0 && bytes[cut] & 0xc0 == 0x80 {
        cut -= 1;
    }
    String::from_utf8_lossy(&bytes[..cut]).into_owned()
}

/// `FUN_6f050190(str, pos, -1)`：先退一字节再跳过 UTF-8 续字节（`b & 0xc0 == 0x80`）。
/// 原版作用于 C 串——上一轮截断写下的 NUL（下标＝当前串长）不是续字节，退到它上面即空转一轮；
/// 多字节名下每轮因此未必恰好退一个码点（见测试样例）。
fn prev_codepoint_start(bytes: &[u8], pos: usize) -> usize {
    let mut i = pos - 1;
    while i > 0 && i < bytes.len() && bytes[i] & 0xc0 == 0x80 {
        i -= 1;
    }
    i
}

/// 截断省略体 `FUN_6f2a2540(src, font, max_w, font_h, dst, dst_cap)`（`0x6f2a2540..0x6f2a26a1`，
/// E-0331 增补 Q11 逐句语义表）。
///
/// - `advance(ch)`：单码点渲染宽（UI 域；原版由 `FUN_6f17fa90(font, …)` 的字形宽累加给出。
///   **E-0334 事实⑦ C8 已闭内环**（`0x6f0db5c0` 适配环逐式＝
///   [`crate::render::frameui::fit_e0334`]，预算式/首超停/used_w 位级在案）——本函数
///   「累加 ≤ max_w」口径为外层承载近似，接线点＝`(取整宽, 原宽, kern)` 三元组适配器
///   （产品 GlyphProvider 只出单 advance，三元组接缝待真字体适配窗；此处不猜））。
///
/// 写序：
/// 1. 空串 → 空；
/// 2. 剥色后长度 `stripped_len`；
/// 3. `fit_chars`＝按宽放得下的前缀码点数，`0` → 空；
/// 4. `fit_bytes`＝该前缀的字节数，`0` → 空；
/// 5. `stripped_len <= fit_bytes` → 原样拷贝（受 `dst_cap` 限），**不拼省略号**；
/// 6. 截断支：`fit_bytes >= dst_cap` 时钳到 `dst_cap − 1`，拷贝该前缀；
/// 7. 退位环：`dec esi` 后 `esi > 0` 起至多 [`RETREAT_ROUNDS`] 轮，每轮退到前一码点首字节处截断并
///    再 `dec esi`，`esi <= 0` 提前停（ASCII 名每轮因此裁掉 2 个码点；多字节名按字节游标走，退到上一轮
///    NUL 上即空转一轮——登记句「至多裁 3 码点」说的是 3 轮，以指令序为准）；
/// 8. 无条件拼接 [`ELLIPSIS`]。
pub fn fit_text_ellipsis(
    src: &str,
    max_w: f32,
    dst_cap: usize,
    advance: &dyn Fn(char) -> f32,
) -> String {
    if src.is_empty() {
        return String::new();
    }
    let bytes = src.as_bytes();
    let stripped_len = strip_color_codes(src).len();
    let mut used = 0.0f32;
    let mut fit_chars = 0usize;
    for ch in src.chars() {
        let a = advance(ch);
        if used + a > max_w {
            break;
        }
        used += a;
        fit_chars += 1;
    }
    if fit_chars == 0 {
        return String::new();
    }
    let fit_bytes = src
        .char_indices()
        .nth(fit_chars)
        .map_or(bytes.len(), |(i, _)| i);
    if fit_bytes == 0 {
        return String::new();
    }
    if stripped_len <= fit_bytes {
        return copy_capped(bytes, dst_cap);
    }
    if dst_cap == 0 {
        return String::new();
    }
    let end = if fit_bytes >= dst_cap {
        dst_cap - 1
    } else {
        fit_bytes
    };
    let mut buf = bytes[..end].to_vec();
    let mut esi = end as isize - 1;
    if esi > 0 {
        for _ in 0..RETREAT_ROUNDS {
            let i = prev_codepoint_start(&buf, esi as usize);
            buf.truncate(i);
            esi = i as isize - 1;
            if esi <= 0 {
                break;
            }
        }
    }
    buf.extend_from_slice(ELLIPSIS.as_bytes());
    String::from_utf8_lossy(&buf).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ADV: fn(char) -> f32 = |_| 1.0;

    #[test]
    fn t_suffix_gate_and_caps() {
        assert!(map_path_accepted("Maps\\Download\\a.w3m", false));
        assert!(map_path_accepted("Maps\\A.W3X", true));
        assert!(!map_path_accepted("Maps\\A.W3X", false), "非 TFT 不收 .w3x");
        assert!(!map_path_accepted("Maps\\a.w3z", true));
        assert!(!map_path_accepted("a.w3m.bak", true));
        assert_eq!(cstr_capped("abcdefghij", 4), "abc");
        assert_eq!(cstr_capped("abc", 4), "abc");
        // cap 5 ⇒ 至多 4 字节；第 5 字节落在第 2 个字的续字节上 ⇒ 按码点边界回落为 1 字。
        assert_eq!(cstr_capped("中文中文中", 5), "中");
    }

    #[test]
    fn t_fit_text_ellipsis_semantic_table() {
        // 1) 空串；3) 首字即超宽 ⇒ 空。
        assert_eq!(fit_text_ellipsis("", 1.0, 16, &ADV), "");
        assert_eq!(fit_text_ellipsis("abc", 0.5, 16, &ADV), "");
        // 5) 整串放得下（stripped_len <= fit_bytes）⇒ 原样拷贝，不拼省略号。
        assert_eq!(fit_text_ellipsis("abcdef", 6.0, 16, &ADV), "abcdef");
        assert_eq!(
            fit_text_ellipsis("abcdefghij", 10.0, 16, &ADV),
            "abcdefghij"
        );
        // 5) 原样拷贝支受 cap 限（Ordinal_501）——同样不拼省略号。
        assert_eq!(fit_text_ellipsis("abcdef", 100.0, 4, &ADV), "abc");
        assert_eq!(fit_text_ellipsis("abcdefghij", 10.0, 6, &ADV), "abcde");
        // 6–8) 截断支：每轮 `esi=FUN_6f050190(esi)` 退到上一码点首字节处写 NUL、再 dec esi，
        // 故 ASCII 名每轮裁 2 码点；`esi<=0` 提前停。fit=4：esi=3 → 长 2 → esi=1 → 长 0 → esi=-1 停。
        assert_eq!(fit_text_ellipsis("abcdefgh", 4.0, 16, &ADV), "...");
        // fit=5：→ 长 3（esi=2）→ 长 1（esi=0 停）。
        assert_eq!(fit_text_ellipsis("abcdefgh", 5.0, 16, &ADV), "a...");
        // fit=6：→ 长 4 → 长 2 → 长 0。
        assert_eq!(fit_text_ellipsis("abcdefgh", 6.0, 16, &ADV), "...");
        // fit=10：三轮到顶 ⇒ 长 8 → 6 → 4。
        assert_eq!(
            fit_text_ellipsis("abcdefghijklmn", 10.0, 16, &ADV),
            "abcd..."
        );
        // 6) cap 钳：fit_bytes(10) >= cap(6) ⇒ 先钳到 5 字节再退位：长 3（esi=2）→ 长 1（esi=0 停）。
        assert_eq!(fit_text_ellipsis("abcdefghijklmn", 10.0, 6, &ADV), "a...");
        // 多字节码点（每字 3 字节、宽 3）：游标按字节走——fit=4 字 ⇒ 12 字节 "中文测试"，
        // esi=11 → 退到 '测' 首字节 8 ⇒ "中文"，esi=7 → 退到 NUL(6) 空转，esi=5 → 退到 '文' 首字节 2 ⇒ "中"。
        let wide = |_: char| 3.0;
        assert_eq!(fit_text_ellipsis("中文测试样例", 12.0, 32, &wide), "中...");
        // fit=5 字 ⇒ 15 字节 "中文测试样"：→ 12 "中文测试"（esi=11）→ 8 "中文"（esi=7）→ NUL 空转（esi=5）。
        assert_eq!(
            fit_text_ellipsis("中文测试样例", 15.0, 32, &wide),
            "中文..."
        );
        // 2) 色码只进 stripped_len 比较：整串放得下时原样保留色码。
        assert_eq!(
            fit_text_ellipsis("|cffff0000ab|r", 20.0, 64, &ADV),
            "|cffff0000ab|r"
        );
    }
}
