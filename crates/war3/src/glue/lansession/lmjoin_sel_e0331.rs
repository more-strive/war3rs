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

// ===========================================================================
// LAN 房间列表行文本装配（FUN_6f2c5c80 纯核；E-0331 增补「MENU-EV3：未决③ 闭」
// ＝probe_e0331c_menu_ev3_rowtext.py 32/32。2026-12-06 M-MISC-W2 消费窗落码）
// ===========================================================================

/// 行装配体（FUN_6f2c5c80，len 0x149 整函数钉 sha256 `598774a2…89ff`，尾 ret 0xc）。
///
/// **接线点登记（未接线）**：FUN_6f2c5c80 的写目的地（`Storm!#501` 覆写的「行」
/// 缓冲）在 `docs/evidence/e0331.md` 增补节与探针里均未钉到字段/出参级——E-0317
/// 契约 C2 是屏 5 `CMapListBoxItem`（地图列表）面，本装配体是屏 8 房间列表行；
/// 产品 `menuflow/lan.rs` 的 `MapListRowOverlay.text`（`format!("{} ({})", …)`）
/// 只是结构复用承载。故本窗只落纯核、不改 lan.rs；待「行」缓冲归属（vtable 槽/
/// 出参面）取证后接线。
pub const FN_GAME_LIST_ROW_TEXT: u32 = 0x6f2c_5c80;
/// 观察者谓词体（FUN_6f2c6c20＝(adv_flags>>4)&1；§R3.obs_bit 字节钉）。
pub const FN_ROW_TEXT_PRED_OBSERVERS: u32 = 0x6f2c_6c20;
/// 裁判谓词体（FUN_6f2e0990＝(adv_flags>>0x16)&1；§R3.ref_bit 字节钉）。
pub const FN_ROW_TEXT_PRED_REFEREES: u32 = 0x6f2e_0990;
/// 测宽体（FUN_6f17fb90；§R1.measure：ecx=font、edx=&buf2、栈:len,f,out）。
pub const FN_MEASURE_WIDTH: u32 = 0x6f17_fb90;
/// 截断省略体（FUN_6f2a2540＝Q11 既有承载 [`fit_text_ellipsis`]）。
pub const FN_FIT_ELLIPSIS: u32 = 0x6f2a_2540;

/// Storm 导入桩（IAT jmp 槽；§R4 四钉）。
pub const IAT_STORM_501: u32 = 0x6f94_e680;
/// Storm!#503 IAT 槽。
pub const IAT_STORM_503: u32 = 0x6f94_e684;
/// Storm!#578 IAT 槽。
pub const IAT_STORM_578: u32 = 0x6f94_e5c4;
/// Storm!#506 IAT 槽。
pub const IAT_STORM_506: u32 = 0x6f94_e750;
/// Storm!#501 跳板站（`0x6f120634＝jmp [IAT_STORM_501]`；真体 0x1503a6c0）。
pub const STORM_ORDINAL_501_VA: u32 = 0x6f12_0634;
/// Storm!#503 跳板站（真体 0x1503ac60）。
pub const STORM_ORDINAL_503_VA: u32 = 0x6f12_063a;
/// Storm!#578 跳板站（真体 0x1503ae30）。
pub const STORM_ORDINAL_578_VA: u32 = 0x6f12_05d4;
/// Storm!#506 跳板站（真体 0x1503ab50）。
pub const STORM_ORDINAL_506_VA: u32 = 0x6f12_06e2;

/// 行/截断/标签/查表缓冲 cap（§R1 每站 0x40；`GAMELIST_OBSERVERS` 查表 cap 同）。
pub const GAME_LIST_ROW_CAP: usize = 0x40;
/// 行标题可用宽常数（`0x6f986398`＝f32 0.3375，bytes `cdccac3e`；§R1.const）。
pub const GAME_LIST_ROW_MAX_W: f32 = 0.3375;
/// `GAMELIST_OBSERVERS` 键串 VA（§R1.key_obs）。
pub const GAMELIST_OBSERVERS_KEY_VA: u32 = 0x6f98_4fbc;
/// `GAMELIST_REFEREES` 键串 VA（§R1.key_ref）。
pub const GAMELIST_REFEREES_KEY_VA: u32 = 0x6f98_4fd0;
/// 查得空回落 `''` 串 VA（§R1.fallback：`mov ecx,0x6f950d90;cmove eax,ecx`）。
pub const GAMELIST_FALLBACK_EMPTY_VA: u32 = 0x6f95_0d90;
/// 格式串 VA＋字面值（§R1.fmt：`"(%u/%u)%s"`；首 %u←块+0xb8（当前数）、
/// 次 %u←块+0xb0（Q10 对合 slots_total））。
pub const GAMELIST_ROW_FMT_VA: u32 = 0x6f98_4fe4;
/// 格式串字面值。
pub const GAMELIST_ROW_FMT: &str = "(%u/%u)%s";
/// 色码头 VA＋字面值（§R1.col503_色彩头：`" |CFFFED312"`）。
pub const GAMELIST_ROW_COLOR_HEAD_VA: u32 = 0x6f98_4ff0;
/// 色码头字面值。
pub const GAMELIST_ROW_COLOR_HEAD: &str = " |CFFFED312";
/// 色码尾 VA＋字面值（§R1.col503_色彩尾：`"|R"`）。
pub const GAMELIST_ROW_COLOR_TAIL_VA: u32 = 0x6f97_a41c;
/// 色码尾字面值。
pub const GAMELIST_ROW_COLOR_TAIL: &str = "|R";
/// 观察者位（adv_flags bit4；§R3.obs_bit `shr eax,4;and eax,1`）。
pub const ADV_FLAG_OBSERVERS: u32 = 1 << 4;
/// 裁判位（adv_flags bit0x16；§R3.ref_bit `shr eax,0x16;and eax,1`）。
pub const ADV_FLAG_REFEREES: u32 = 1 << 0x16;

/// Storm!#501（真体 0x1503a6c0）覆写原语：`dst[0]` 起覆写＋NUL 收尾＋cap−1
/// 截断，返回拷贝长度（§R5.501_overwrite/501_cap 向量位级；尾部原字节保留）。
/// `cap == 0` 契约外（向量最小 cap=4），不定义。
pub fn storm_str_501(dst: &mut [u8], src: &[u8], cap: usize) -> usize {
    assert!(cap >= 1 && cap <= dst.len(), "cap 契约外");
    let n = src.len().min(cap - 1);
    dst[..n].copy_from_slice(&src[..n]);
    dst[n] = 0;
    n
}

/// Storm!#503（真体 0x1503ac60）有界追加原语：在 `dst[..cap]` 的首个 NUL 处
/// 接续 `src`（受 `cap−1` 界）；`dst[..cap]` 内无 NUL ⇒ 不拷贝、仅守卫
/// `NUL@dst[cap−1]`；返回新长度（§R5.503_cat/cat_empty/cat_nonul 向量位级）。
/// 守卫站与追加尾 NUL 的写序不可分辨（向量两形同果），按行为级落。
pub fn storm_str_503(dst: &mut [u8], src: &[u8], cap: usize) -> usize {
    assert!(cap >= 1 && cap <= dst.len(), "cap 契约外");
    match dst[..cap].iter().position(|&b| b == 0) {
        Some(p) => {
            let room = cap - p - 1;
            let n = src.len().min(room);
            dst[p..p + n].copy_from_slice(&src[..n]);
            dst[p + n] = 0;
            dst[cap - 1] = 0;
            p + n
        }
        None => {
            dst[cap - 1] = 0;
            cap - 1
        }
    }
}

/// Storm!#506（真体 0x1503ab50）＝strlen（§R5.506 向量；仅首参有效）。
pub fn storm_str_506(s: &[u8]) -> usize {
    s.iter().position(|&b| b == 0).unwrap_or(s.len())
}

/// Storm!#578（真体 0x1503ae30）有界格式化承载形：Rust 格式化后按 `cap−1`
/// 字节截断＋NUL 语义（§R5.snprintf 向量；`%u`/`%s`/`%%` 展开属 CRT 公有行为
/// ——引擎体 `0x1503a3f0` 委托 MSVCR `!_vsnprintf`，格式串字节已 §R1 钉）。
pub fn storm_str_578_capped(body: String, cap: usize) -> Vec<u8> {
    let mut b = body.into_bytes();
    b.truncate(cap - 1);
    b
}

/// LAN 房间列表行文本装配纯核（FUN_6f2c5c80 七站序；**静态钉级**——整函数无
/// 执行台向量，站序/字段源均 §R1/§R3 静态字节钉）。
///
/// - 输入：局名（`this+0xc` 块首）、当前数（块+0xb8→`[this+0xc4]`）、总槽
///   （块+0xb0→`[this+0xbc]`）、`adv_flags`（Q10 解码出参块+0x34）、两条标签
///   本地化串（键名是钉、串值是本地化面＝显式输入）、测宽闭包
///   （FUN_6f17fb90 承载：输入 buf2 与 font_h、输出宽）、font_h、截断内环
///   advance（[`fit_text_ellipsis`] 既有承载的逐字宽闭包）；
/// - 输出＝行文本字节串（cap 0x40）＝局名（截断）＋金色码包裹的
///   `(cur/max)观察者/裁判标签`。
pub fn game_list_row_text(
    game_name: &str,
    cur: u32,
    max: u32,
    adv_flags: u32,
    observers_label: &str,
    referees_label: &str,
    measure: &dyn Fn(&[u8], f32) -> f32,
    font_h: f32,
    advance: &dyn Fn(char) -> f32,
) -> Vec<u8> {
    // ① 键选：观察者谓词≠0→OBSERVERS；否则裁判谓词≠0→REFEREES；两假→查表
    //    空回落 ''（cmove；§R1.key_obs/key_ref/fallback＋§R3 两谓词位）。
    let label = if adv_flags & ADV_FLAG_OBSERVERS != 0 {
        observers_label
    } else if adv_flags & ADV_FLAG_REFEREES != 0 {
        referees_label
    } else {
        ""
    };
    // ② 格式化：Storm!#578(buf2, 0x40, "(%u/%u)%s", cur, max, label)——
    //    首 %u←[this+0xc4]、次 %u←[this+0xbc]（§R1.fmt_args）。
    let buf2 = storm_str_578_capped(format!("({}/{}){}", cur, max, label), GAME_LIST_ROW_CAP);
    // ③ 测宽：Storm!#506 strlen(buf2)→FUN_6f17fb90(ecx=font, edx=&buf2, len, f, out)。
    let _ = storm_str_506(&buf2);
    let w = measure(&buf2, font_h);
    // ④ 截断：FUN_6f2a2540(src=局名, font, max_w=0.3375−测宽, font_h, dst, 0x40)；
    //    fit_chars==0→空（Q11 既有承载）。
    let truncated = fit_text_ellipsis(
        game_name,
        GAME_LIST_ROW_MAX_W - w,
        GAME_LIST_ROW_CAP,
        advance,
    );
    // ⑤ 列装：#501 覆写行＝截断局名→#503 ×3（色码头→buf2→色码尾；cap 0x40 每站）。
    let mut row = [0u8; GAME_LIST_ROW_CAP];
    storm_str_501(&mut row, truncated.as_bytes(), GAME_LIST_ROW_CAP);
    storm_str_503(
        &mut row,
        GAMELIST_ROW_COLOR_HEAD.as_bytes(),
        GAME_LIST_ROW_CAP,
    );
    storm_str_503(&mut row, &buf2, GAME_LIST_ROW_CAP);
    storm_str_503(
        &mut row,
        GAMELIST_ROW_COLOR_TAIL.as_bytes(),
        GAME_LIST_ROW_CAP,
    );
    let len = storm_str_506(&row);
    row[..len].to_vec()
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
