//! UI 截断省略纯核（E-0331 Q11/GAMENAME-EV，FUN_6f2a2540）。
//!
//! 证据：docs/evidence/e0331.md Q11 与 GAMENAME-EV 的退位环勘正；
//! evidence/summaries/e0331-mapinfo-layout-stmts.txt，E-0287 增补二行名字消费。
//! 从 glue::lansession::lmjoin_sel_e0331 原样迁移，菜单与装载行共用单源。
//! advance 闭包仍为既有外层近似；原宽/kerning 三元组适配沿 E-0334 未决，
//! 不借本次归属调整补全字体度量或改变边界行为。

/// 截断支拼接的省略号（`DAT_6f974f6c`）。
pub const ELLIPSIS: &str = "...";
/// 退位环轮数上限（`ebx=0..2`）。
const RETREAT_ROUNDS: usize = 3;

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

/// `FUN_6f050190(str, idx)`＝`push -1; call FUN_6f050160`（真体 `0x6f050160..0x6f050198`，
/// E-0331 增补 GAMENAME-EV 字节勘正）：**先查 `str[idx]`**——`idx<=0`／NUL／非续字节
/// （ASCII、多字节首字节）原样返回 `idx`；是续字节（`b & 0xc0 == 0x80`）才按 `step=-1`
/// 逐字节退到码点首字节。即「含第 `idx` 字节的码点的首字节下标」。
///
/// 2026-12-15 勘正：旧承载按「先退一字节再跳续字节」建模（ASCII 每轮裁 2 码点）——
/// 与 `0x6f050170 mov al,[ecx+edx]`（首查 `[str+idx]`）不符，作废。
fn prev_codepoint_start(bytes: &[u8], idx: usize) -> usize {
    let mut i = idx;
    while i > 0 && i < bytes.len() && bytes[i] & 0xc0 == 0x80 {
        i -= 1;
    }
    i
}

/// 截断省略体 `FUN_6f2a2540(src, font, max_w, font_h, dst, dst_cap)`（`0x6f2a2540..0x6f2a26a1`，
/// E-0331 增补 Q11 逐句语义表）。///
/// - `advance(ch)`：单码点渲染宽（UI 域；原版由 `FUN_6f17fa90(font, …)` 的字形宽累加给出。
///   **E-0334 事实⑦ C8 已闭内环**（`0x6f0db5c0` 适配环逐式＝
///   [`crate::render::frameui::fit_e0334`]，预算式/首超停/used_w 位级在案）——本函数
///   「累加 ≤ max_w」口径为外层承载近似，接线点＝`(取整宽, advance, kern)` 三元组适配器
///   （产品 GlyphProvider 只出单 advance，三元组接缝待真字体适配窗；此处不猜））。
///
/// 写序：
/// 1. 空串 → 空；
/// 2. 剥色后长度 `stripped_len`；
/// 3. `fit_chars`＝按宽放得下的前缀码点数，`0` → 空；
/// 4. `fit_bytes`＝该前缀的字节数，`0` → 空；
/// 5. `stripped_len <= fit_bytes` → 原样拷贝（受 `dst_cap` 限），**不拼省略号**；
/// 6. 截断支：`fit_bytes >= dst_cap` 时钳到 `dst_cap − 1`，拷贝该前缀；
/// 7. 退位环（`0x6f2a262d..0x6f2a264c`）：`dec esi` 后 `esi > 0` 起至多 [`RETREAT_ROUNDS`] 轮，每轮
///    `esi = FUN_6f050190(dst, esi)` 截到码点首字节并写 NUL、再 `dec esi`，`esi <= 0` 提前停——
///    **每轮恰裁 1 个码点**（ASCII 与多字节同；至多裁 3 码点给省略号腾位）。2026-12-15 勘正：
///    旧注「ASCII 每轮裁 2 码点／NUL 上空转一轮」系对 `FUN_6f050190` 的误读，作废；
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
    // `0x6f2a262d dec esi`：游标落在串末字节（`dst[end]`＝NUL）。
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
        // 6–8) 截断支：`dec esi` 后每轮 `esi=FUN_6f050190(dst,esi)`（先查 dst[esi]；非续字节原样
        // 返回）截一字节并写 NUL、再 dec esi——**每轮恰裁 1 码点**（ASCII 与多字节同）；
        // `esi<=0` 提前停。2026-12-15 勘正（旧注「ASCII 每轮裁 2 码点」作废）。
        // fit=4：长 4 → 3 → 2 → 1（esi=0 停）。
        assert_eq!(fit_text_ellipsis("abcdefgh", 4.0, 16, &ADV), "a...");
        // fit=5：长 5 → 4 → 3 → 2。
        assert_eq!(fit_text_ellipsis("abcdefgh", 5.0, 16, &ADV), "ab...");
        // fit=6：长 6 → 5 → 4 → 3。
        assert_eq!(fit_text_ellipsis("abcdefgh", 6.0, 16, &ADV), "abc...");
        // fit=10：三轮到顶 ⇒ 长 10 → 9 → 8 → 7。
        assert_eq!(
            fit_text_ellipsis("abcdefghijklmn", 10.0, 16, &ADV),
            "abcdefg..."
        );
        // 6) cap 钳：fit_bytes(10) >= cap(6) ⇒ 先钳到 5 字节再退位：长 5 → 4 → 3 → 2。
        assert_eq!(fit_text_ellipsis("abcdefghijklmn", 10.0, 6, &ADV), "ab...");
        // 多字节码点（每字 3 字节、宽 3）：fit=4 字 ⇒ 12 字节 "中文测试"，esi=11 → dst[11] 为
        // '试' 续字节 → 退到首字节 9 ⇒ "中文测"，esi=8 → '测' 首字节 6 ⇒ "中文"，esi=5 → '文' 首字节 3 ⇒ "中"。
        let wide = |_: char| 3.0;
        assert_eq!(fit_text_ellipsis("中文测试样例", 12.0, 32, &wide), "中...");
        // fit=5 字 ⇒ 15 字节 "中文测试样"：12 "中文测试" → 9 "中文测" → 6 "中文"。
        assert_eq!(
            fit_text_ellipsis("中文测试样例", 15.0, 32, &wide),
            "中文..."
        );
        // 原版截图对拍向量（E-0331 增补 GAMENAME-EV；用户 2026-12-15 原版大厅截图）：原版局名＝31
        // 原始字节（尾 2 字节残缺，适配环不计）⇒ 前 11 码点 29 字节「当地局域网内的游戏 (」放得下而
        // 串更长 ⇒ 截断支自 29 字节起退位三轮（每轮恰裁 1 码点：'('、' '、'戏'）＝「当地局域网内的游」
        // ＋省略号。残尾非 UTF-8 无法以 `&str` 表达——退位环只依赖截点 29 字节，故以等价构造对拍：
        // max_w=10.0（宽字符 1.0／ASCII 0.5）恰容 11 码点＝29 字节，源串更长。
        {
            let mixed = |ch: char| if ch.is_ascii() { 0.5 } else { 1.0 };
            assert_eq!(
                fit_text_ellipsis("当地局域网内的游戏 (愤怒小仙儿)", 10.0, 32, &mixed),
                "当地局域网内的游..."
            );
        }
        // 2) 色码只进 stripped_len 比较：整串放得下时原样保留色码。
        assert_eq!(
            fit_text_ellipsis("|cffff0000ab|r", 20.0, 64, &ADV),
            "|cffff0000ab|r"
        );
    }
}
