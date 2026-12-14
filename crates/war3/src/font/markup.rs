//! 文本修饰文法逐码点解析与行布局（E-0111 五返回码状态机+markup_disables/nowrap 位链+E-0224 断点原版形 markup_walk+行内测试）。
use super::*;

// ============================================================================
// E-0111 修饰文法逐码点解析（追加段，2026-11-13 P1 前端实装班续班·线二消费刀，
// 纯消费零新 E-ID）：
//
// 定案（docs/evidence/e0111.md 增补段 事实①④ + evidence/summaries/
// e0111-render-modifiers.txt 断言 198/198 双跑同哈希）：逐字符解析函数=
// FUN_6f0d8780（GxuFontUtil 带，全引擎唯一共享解析器，E8 普查恰 11 caller/9
// 函数），UTF-8 码点读取=FUN_6f0501a0（-1=串尾）。返回码五类：
// 0=|c 色设（FUN_6f029c80(0xff,b1,b2,b3) 打包 0xAARRGGBB——首对 AA 校验后
// 弃用、本层 alpha 恒 ff，他层无重放已证＝e0111 增补未决 a 收口）、1=|r 复
// 位、2=行断（裸 \n、\r、\r\n、|n/|N）、3=|| 转义、4=普通字符；畸形 |c（剩
// 余<10 或 4 对 hex 任一非法）→'|' 字面回退、后续按普通文本重解析**无吞字**。
//
// 容忍语义（事实②）：未闭合 |C<8hex> 色态持续到本布局块行尾、染色非吞字；
// 布局逐行执行、每行以基色（ctx+0x88）重启、换行后色不跨行延续；行首换行
// 吞除（首 token 探测返 2=跳过并上移一行）。旗标门：IGNORECOLORCODES→
// |c/|C/|r/|R 全字面 '|' 回退、IGNORENEWLINES→|n/|N 字面回退，裸 \n/\r 在
// 转义分派**之前**判行断、不受该旗标门控；转义分派整门=!(colorDisable &&
// newlineDisable)——双旗标同置时连 `||` 也字面。
//
// 本段无门（非 fontraster）：默认档发射面（render::frameui）与栅格门内
// layout_markup（font::raster）共用同一转录，状态机只写一份。第二源对合：
// E-0125 消费点实录聊天色码格式串 `|CFFFED312%s:|R %s`
// （crate::glue::cases::CHAT_COLOR_FORMAT，tests/glue_cases_e0144.rs 同锚）。
//
// 行高/行进沿留口径刷新（2026-11-13 线E-1 消费刀）：原「FUN_6f0d0310 体
// 未取证、行进值不落码不猜」由 **E-0224 事实①〔问③〕** 闭合——行高等价形
// =[`markup_line_height`]（无门）、四件=font::raster::line_metrics（栅格门）、
// 发射面缺省接线=render::frameui::text_markup_quads_e0224（显式 line_advance
// 入参保留为覆写）。断行规则同步升级=E-0224 事实④ 原版形（markup_walk 档
// 注）；顶点色发射层 alpha 恒基色=E-0224 事实③ 精化（两层并立）。
// ============================================================================

/// 逐码点解析返回码五类（FUN_6f0d8780 返回码 0/1/2/3/4 的一一对合；`End`=
/// FUN_6f0501a0 串尾 -1，非五返码成员、为解析器停机面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkupToken {
    /// 返码 0：`|c`/`|C` 色设——0xFFRRGGBB 打包（首对 AA 已校验后弃用，
    /// alpha 恒 0xff；E-0111 增补未决 a 无重放定案）。
    ColorSet(u32),
    /// 返码 1：`|r`/`|R` 色复位（回到基色 ctx+0x88）。
    ColorReset,
    /// 返码 2：行断（裸 `\n`、`\r`、`\r\n`、`|n`/`|N`；`\r\n` 计一次、消耗 2）。
    LineBreak,
    /// 返码 3：`||` 转义（产出单字面 `|`）。
    Escape,
    /// 返码 4：普通字符（UTF-8 码点；含畸形 `|c` 的 `|` 字面回退产出）。
    Char(char),
    /// 串尾（FUN_6f0501a0 -1）。
    End,
}

/// 修饰文法逐码点解析器（FUN_6f0d8780 的忠实转录；单步推进=一次 `next_token`，
/// 消耗计数出参=EDX 字节数，颜色出参随 [`MarkupToken::ColorSet`] 承载）。
///
/// 状态无关性（E-0111 转录边界）：token 边界不依赖当前色值——色值只影响
/// 顶点色，由消费方（[`markup_walk`]）在行重启时重置；本解析器只管位置。
#[derive(Debug, Clone)]
pub struct MarkupParser<'a> {
    text: &'a str,
    pos: usize,
}

impl<'a> MarkupParser<'a> {
    /// 以原文建解析器。
    pub fn new(text: &'a str) -> Self {
        Self { text, pos: 0 }
    }

    /// 未消费余文（畸形回退后「后续按普通文本重解析」的观察面）。
    pub fn rest(&self) -> &'a str {
        &self.text[self.pos..]
    }

    /// 当前字节位（E-0224 事实④ 词首站回退用：续行重解析位——FUN_6f0d8e40 回退分支
    /// 把扫描器拨回站偏移 local_18 后自词首重扫；仅消费方走查面使用）。
    pub fn byte_pos(&self) -> usize {
        self.pos
    }

    /// 拨至字节位（E-0224 事实④ 断点回退面；`pos` 必须落在字符边界上——消费方以
    /// 本解析器记录的 token 起始位回拨，恒为边界）。
    pub fn seek(&mut self, pos: usize) {
        assert!(pos <= self.text.len() && self.text.is_char_boundary(pos));
        self.pos = pos;
    }

    /// 单步推进（返码五类 + 消耗字节数）。
    ///
    /// `color_disable`=IGNORECOLORCODES 合成位、`newline_disable`=
    /// IGNORENEWLINES 合成位（[`markup_disables`] 两级位链产物）。
    pub fn next_token(
        &mut self,
        color_disable: bool,
        newline_disable: bool,
    ) -> (MarkupToken, usize) {
        // 拷出 &'a str（Copy，不借 self）——后续只动 pos。
        let rest: &'a str = self.text;
        let cur = &rest[self.pos..];
        // 裸 \n/\r 在转义分派之前判行断（E-0111 事实②），不受旗标门控。
        let first = match cur.chars().next() {
            None => return (MarkupToken::End, 0),
            Some(c) => c,
        };
        if first == '\n' {
            self.pos += 1;
            return (MarkupToken::LineBreak, 1);
        }
        if first == '\r' {
            // \r 吞后随 \n（\r\n 计一次行断、消耗 2）。
            if cur[1..].starts_with('\n') {
                self.pos += 2;
                return (MarkupToken::LineBreak, 2);
            }
            self.pos += 1;
            return (MarkupToken::LineBreak, 1);
        }
        if first == '|' && !(color_disable && newline_disable) {
            // 次字符 switch（'|' 与后续 token 均为 ASCII，字节切片安全）。
            let bytes = cur.as_bytes();
            let second = bytes.get(1).copied();
            match second {
                // |c/|C 色设：仅当 colorDisable==0；总长 10（'|'+'c'+8hex），
                // 剩余<10 或任一 hex 非法 → '|' 字面回退（消耗 1，无吞字）。
                Some(b'C') | Some(b'c') if !color_disable => {
                    if bytes.len() >= 10 && bytes[2..10].iter().all(u8::is_ascii_hexdigit) {
                        let hex = |b: u8| -> u32 {
                            (b as char).to_digit(16).expect("is_ascii_hexdigit 已验")
                        };
                        let aa = hex(bytes[2]) * 16 + hex(bytes[3]);
                        let rr = hex(bytes[4]) * 16 + hex(bytes[5]);
                        let gg = hex(bytes[6]) * 16 + hex(bytes[7]);
                        let bb = hex(bytes[8]) * 16 + hex(bytes[9]);
                        // 首对 AA 校验后弃用、FUN_6f029c80(0xff,RR,GG,BB)
                        // 打包——alpha 恒 0xff（E-0111 增补段）。
                        let _ = aa;
                        let packed = 0xFF00_0000 | (rr << 16) | (gg << 8) | bb;
                        self.pos += 10;
                        return (MarkupToken::ColorSet(packed), 10);
                    }
                    self.pos += 1;
                    return (MarkupToken::Char('|'), 1);
                }
                // |n/|N 行断：仅当 newlineDisable==0；剩余<2 → 字面。
                Some(b'N') | Some(b'n') if !newline_disable => {
                    if bytes.len() >= 2 {
                        self.pos += 2;
                        return (MarkupToken::LineBreak, 2);
                    }
                    self.pos += 1;
                    return (MarkupToken::Char('|'), 1);
                }
                // |r/|R 复位：仅当 colorDisable==0；剩余<2 → 字面。
                Some(b'R') | Some(b'r') if !color_disable => {
                    if bytes.len() >= 2 {
                        self.pos += 2;
                        return (MarkupToken::ColorReset, 2);
                    }
                    self.pos += 1;
                    return (MarkupToken::Char('|'), 1);
                }
                // || 转义（返码 3；分派门已过即生效——单旗标下仍转义）。
                Some(b'|') => {
                    self.pos += 2;
                    return (MarkupToken::Escape, 2);
                }
                // 其余/被禁用分支：'|' 字面、消耗 1——后续按普通文本重解析，
                // 无吞字（E-0111 事实①）。
                _ => {
                    self.pos += 1;
                    return (MarkupToken::Char('|'), 1);
                }
            }
        }
        // 普通字符：一个 UTF-8 码点（FUN_6f0501a0）。
        let len = first.len_utf8();
        self.pos += len;
        (MarkupToken::Char(first), len)
    }
}

/// FDF FontFlags 位集 → 解析器双禁用（E-0188 ⑥ 两级位重映射链消费：
/// [`FONTFLAGS_TO_ENGINE`] → [`ENGINE_TO_LAYOUT`]，合成位
/// IGNORECOLORCODES→0x800 禁色、IGNORENEWLINES→0x1000 禁行断；
/// E-0111 事实④「合成：三消费面测/发处逐位与」）。返回
/// `(color_disable, newline_disable)`。
pub fn markup_disables(font_flags: u32) -> (bool, bool) {
    let layout = markup_layout_bits(font_flags);
    ((layout & 0x800) != 0, (layout & 0x1000) != 0)
}

/// FDF FontFlags 位集 → 单行即止（NOWRAP：E-0111 事实④「引擎位 2=NOWRAP
/// 单行即止 FUN_6f0d7e30 &2 break」；链 0x1→0x40→布局位 2）。
pub fn markup_nowrap(font_flags: u32) -> bool {
    markup_layout_bits(font_flags) & 2 != 0
}

/// FDF FontFlags 位集 → FIXEDCOLOR（E-0224 事实③ 引擎位 8：发射前基色预填全部页
/// 色数组、`|c`/`|r` 惰性——FUN_6f0da870 `uVar18=this+0x70&8` 门；链
/// 0x10→0x400→布局位 8）。
pub fn markup_fixedcolor(font_flags: u32) -> bool {
    markup_layout_bits(font_flags) & 8 != 0
}

/// FDF FontFlags 位集 → FIXEDSIZE（E-0224 事实① 引擎位 4：FUN_6f0da630 行高源切
/// 帧高链 vs 面像素高；链 0x8→0x200→布局位 4——行高源切换由调用方以
/// [`markup_line_height`] 入参承载，本谓词仅供消费方判别）。
pub fn markup_fixedsize(font_flags: u32) -> bool {
    markup_layout_bits(font_flags) & 4 != 0
}

/// 两级位表链端（E-0188 ⑥：FDF 位→引擎复合位→布局位）。
fn markup_layout_bits(font_flags: u32) -> u32 {
    let mut engine = 0u32;
    for (src, dst) in FONTFLAGS_TO_ENGINE {
        if font_flags & src != 0 {
            engine |= dst;
        }
    }
    let mut layout = 0u32;
    for (src, dst) in ENGINE_TO_LAYOUT {
        if engine & src != 0 {
            layout |= dst;
        }
    }
    layout
}

/// 行高（E-0224 事实① 重建侧等价形）：`行高 = max(帧高链值, 2.0/全局 Y 缩放)`
/// ——FUN_6f0da630 写站 `ctx+0x1c = max(ctx+0x18, 2.0/DAT_6fbbd358)`；帧高链值
/// =槽66 FUN_6f0999d0 形（帧字号 +0x34 直取→字体柄→父链→默认表），FIXEDSIZE
/// （引擎位 4）时改取面像素高/缩放（FUN_6f0cf000 等价值）——由调用方入参承载。
pub fn markup_line_height(frame_height: f32, y_scale: f32) -> f32 {
    frame_height.max(2.0 / y_scale)
}

/// 0xFFRRGGBB 打包色 → `[r,g,b,a]` 0..1（alpha=0xff→1.0；E-0111 解析层
/// alpha 恒 ff、无重放——顶点色 alpha 位语义按档内定案）。
pub fn unpack_markup_color(packed: u32) -> [f32; 4] {
    [
        ((packed >> 16) & 0xFF) as f32 / 255.0,
        ((packed >> 8) & 0xFF) as f32 / 255.0,
        (packed & 0xFF) as f32 / 255.0,
        1.0,
    ]
}

/// markup 行对齐三态（E-0217 事实② this+0x68：0=左/1=中 宽×0.5 取负/
/// 2=右 −宽；TEXTBLOCK 壳 bit0/1/2→水平 0/1/2 同值域，事实①）。
///
/// 与 `font::raster::Align`（`fontraster` 门内既有面）同证据形；本枚举为
/// 无门面，供默认档发射面（render::frameui）与栅格门内 layout_markup 共用，
/// **不改动既有 raster::Align**。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkupAlign {
    /// 0=左。
    Left = 0,
    /// 1=中（宽×0.5 取负）。
    Center = 1,
    /// 2=右（−宽）。
    Right = 2,
}

impl MarkupAlign {
    /// 行起点 x 偏移（E-0217 事实②对齐支：左 0/中 −宽×0.5/右 −宽）。
    pub fn start_x(self, line_width: f32) -> f32 {
        match self {
            MarkupAlign::Left => 0.0,
            MarkupAlign::Center => -line_width * 0.5,
            MarkupAlign::Right => -line_width,
        }
    }
}

/// 行内一个带色字符（顶点色=E-0111 已证染色语义；`x`/`advance` 为消费方
/// 度量源供给的行内笔位——本面不产度量）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MarkupRowChar {
    /// 字符（Escape/字面回退产出 `'|'` 同为普通字符承载）。
    pub ch: char,
    /// 顶点色 `[r,g,b,a]` 0..1（行基色重启语义已应用）。
    pub color: [f32; 4],
    /// 行内笔位 x（前序 advance 累计；未含对齐偏移）。
    pub x: f32,
    /// 本字符 advance（消费方度量源值；本面只累计不产值）。
    pub advance: f32,
}

/// 一行 markup 布局产物（宽度断行/显式断行后的发射行；行进值不在本面——
/// 未决沿留见段首注记）。
#[derive(Debug, Clone, PartialEq)]
pub struct MarkupRow {
    /// 行内带色字符序（空行=空 Vec；空行也计行进——y 索引面）。
    pub chars: Vec<MarkupRowChar>,
    /// 行宽（=advance 累计）。
    pub width: f32,
    /// 本行保留字符的原文源切片面（`CTextArea` 行串成串单源，E-0325 增补三消费刀）。
    pub source: MarkupRowSource,
}

/// 一行的原文源切片面（[`markup_row_sources`] 的产物面）：区间＝本行**保留字符**在原文中的
/// 字节跨度 `[start, end)`——行首空白吞除与断行行尾随空白裁之后的字符为准，字符间的
/// `|c`／`|r` 码随跨度落入区间；区间**起于首字符**，其之前的色码在区间外，由
/// `lead_color` 承接（续行携色）。空行 `start == end`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MarkupRowSource {
    /// 首保留字符的字节位。
    pub start: usize,
    /// 末保留字符的字节终位（开区间）。
    pub end: usize,
    /// 首保留字符的色（`0xFFRRGGBB` 打包；`None`＝基色）。
    pub lead_color: Option<u32>,
}

impl MarkupRowSource {
    /// 自逐字符源记录取前 `keep` 个字符的跨度。
    fn of(src: &[RowCharSrc], keep: usize) -> Self {
        match src.first().filter(|_| keep > 0) {
            Some(first) => Self {
                start: first.start,
                end: src[keep - 1].end,
                lead_color: first.lead,
            },
            None => Self {
                start: src.first().map_or(0, |s| s.start),
                end: src.first().map_or(0, |s| s.start),
                lead_color: None,
            },
        }
    }
}

/// 走查内逐字符源记录（与 [`MarkupRowChar`] 同序；[`markup_walk`] 私有态）。
#[derive(Debug, Clone, Copy)]
struct RowCharSrc {
    start: usize,
    end: usize,
    lead: Option<u32>,
}

/// markup 感知逐码点行布局走查（E-0111 事实①② + E-0224 事实④ 断点偏好/E-0224 事实③
/// 顶点色链的单次转录；度量源与发射由调用方注入，故默认档/栅格门共用同一份
/// 状态机面）。
///
/// 逐规则（E-0111 在案定案 + E-0224 事实④ 升级，2026-11-13 线E-1 消费刀）：
/// - 行首换行吞除（E-0111 事实②，首 token 探测返 2=跳过）；宽断后的续行
///   另有**行首空白前瞻吞除**（E-0224 事实④ FUN_6f0d8e40 尾分支——FUN_6f0501a0
///   原始码点连续 iswspace 一次吞过；仅硬切路径 `bVar3` 门内生效）。
/// - 显式断行/宽度断行均结束当前行，**每行以基色重启**（ctx+0x88，色不跨行；
///   词首站回退的续行经解析器回拨重扫——色态自基色重放，E-0224 事实③ 行重启）。
/// - 未闭合 `|C<8hex>` 色态持续到行尾、染色非吞字；**`|c` 顶点色=新 RGB +
///   基色 alpha**（E-0224 事实③：alpha 字节恒取基色 ctx+0x2f，`CONCAT13` 覆写；
///   E-0111「解析层 alpha 恒 ff」为解析面事实，发射面按基色链）。
/// - **FIXEDCOLOR**（[`markup_fixedcolor`]，引擎位 8）：`|c`/`|r` 惰性、
///   全行顶点色恒基色（FUN_6f0da870 `&8` 门——发射前基色预填全部页色数组）。
/// - 宽度断行（E-0224 事实④ FUN_6f0db5c0/6f0d8e40/6f0d8d80 原版形，非 CJK 路径
///   `DAT_6fbbd35c==0`，FRIZQT 西文语料）：
///   - 测宽预算**含首超字符**（db5c0 顶部 `pcVar8 += local_24` 先于宽度检查、
///     溢出分支零回退）——硬切行可超 `max_width` 至多一字符步进；
///   - 词首站记录：非空白→空白迁移站（`iswspace(cur) && !prev_ws`，站=ws
///     串首字符位；字面空格 0x20 另置 `bVar3`——仅 0x20 置位，其余空白不置）；
///   - 首超后**词首站回退**：预算尾非空白 ∧ 见过字面 0x20 ∧ ¬NOWRAP（复合
///     位 0x40 门禁）三条件齐 → 行=站前缀（解析器回拨至站、续行自词首重扫，
///     站起 ws 串被前瞻吞除）；任一不满足 → 硬切（预算含首超字符并入行）；
///   - 断行行（宽度断+显式断）**尾随空白裁**（FUN_6f0d8d80：尾随 iswspace
///     串裁除）；末行（整串恰容）不裁不吞（d6e10 `local_10==strlen` 分支）；
///   - NOWRAP（[`markup_nowrap`]）→ 回退门禁+首行发射后即止（d7e30 &2）。
/// - 文本耗尽/全断行 → 不再产行（空文零行；行尾 End 不产空尾行）。
/// - 边角注记：引擎回退吞除用原始码点读（裸 `\n` 亦按 iswspace 吞）；重建侧
///   行断 token 统一交 E-0111 行首吞除面（回退站后紧跟 `|n` 产空行 vs 重建侧
///   吞除——边角差异沿留）；宽度比较 ±0.5 表值（DAT_6f9517c0）未 dump，取无
///   松差比较。
///
/// `advance_of` 为字符度量源（栅格缓存/provider advance）；`on_row` 逐发射
/// 行回调（含空行——空行计行进，消费方据此排 y）。
///
/// **kern 对差值内联（2026-11-15 kern 感知刀，E-0234⑦）**：原版测宽
/// FUN_6f0db5c0 的 advance 链与发射体同源（E-0224③「kerning 同事实③」
/// ——缓存值=ceil(度量)+FUN_6f0d8370(前字,当前字)）⇒ 预算累计**含**对差值。
/// 重建侧等价形：行内 kern 累计 `cum += kern_pair_e0234(行内前一发射字形,
/// 当前字形)`（色码/复位 token 不更新前字——`local_38=local_50` 仅字形
/// 分支尾；行首无 kern=每行独立执行），**笔位 x=pen+cum**（kern 计入当前
/// 字形）、预算比较 `x+advance>max_width`、行宽=pen+cum。非 '1'/'l' 相邻
/// 对 kern=0——既有断行行为零变化（E-0224④ 断行测试期望值维持）。
pub fn markup_walk(
    text: &str,
    font_flags: u32,
    base_color: [f32; 4],
    max_width: f32,
    advance_of: &mut dyn FnMut(char) -> f32,
    on_row: &mut dyn FnMut(&MarkupRow),
) {
    let (color_disable, newline_disable) = markup_disables(font_flags);
    let nowrap = markup_nowrap(font_flags);
    let fixedcolor = markup_fixedcolor(font_flags);
    let mut parser = MarkupParser::new(text);
    // 字节位镜像（token 起始位记录供词首站回拨；seek 后同步）。
    let mut byte_cursor = 0usize;
    // 宽断后续行行首空白吞除门（E-0224 事实④ d8e40 尾分支 bVar3 路径）。
    let mut swallow_leading_ws = false;
    // 宽断续行携色（**源切片面独有**：行首色码在回拨点之前、不入续行区间，由
    // `MarkupRowSource::lead_color` 承接——`CTextArea` 行解析 `|c` 末色探针〔E-0168②〕的
    // 行串成串承载；显式断行后清）。`MarkupRowChar.color` 的每行基色重启（E-0111②）不变。
    let mut lead_carry: Option<u32> = None;
    'rows: loop {
        // 行首换行吞除（E-0111，首 token 探测）。
        let mut first = {
            let t = parser.next_token(color_disable, newline_disable);
            byte_cursor += t.1;
            t
        };
        while first.0 == MarkupToken::LineBreak {
            first = {
                let t = parser.next_token(color_disable, newline_disable);
                byte_cursor += t.1;
                t
            };
        }
        // 宽断后行首空白前瞻吞除（E-0224 事实④：吞连续 iswspace 一次；行断 token
        // 不在吞除内——交上行换行吞除/行循环空行面）。
        if swallow_leading_ws {
            swallow_leading_ws = false;
            while let MarkupToken::Char(c) = first.0 {
                if !c.is_whitespace() {
                    break;
                }
                first = {
                    let t = parser.next_token(color_disable, newline_disable);
                    byte_cursor += t.1;
                    t
                };
            }
        }
        if matches!(first.0, MarkupToken::End) {
            // 文本耗尽（含吞除耗尽）：未开行不产行。
            return;
        }
        // 行内状态（E-0224 事实④ FUN_6f0d8e40 扫描态：bVar3/local_14/local_18/local_20）。
        let mut row: Vec<MarkupRowChar> = Vec::new();
        // 逐字符源记录与当前色码（源切片面；FIXEDCOLOR 下色码惰性＝不记；宽断续行承接入色）。
        let mut row_src: Vec<RowCharSrc> = Vec::new();
        let mut cur_packed: Option<u32> = lead_carry;
        let mut pen = 0.0f32;
        // 行内 kern 累计（E-0234⑦ kern 感知刀：kernInto 当前字形——行首
        // 重置=每行独立执行 local_38 自 0 起）。
        let mut kern_cum = 0.0f32;
        let mut color = base_color;
        let mut saw_space = false; // bVar3：字面空格 0x20（其余空白不置）。
        let mut prev_ws = false; // local_14：前一非色 token 是否 iswspace。
                                 // 词首站：(行内字符序, token 起始字节位)——非空白→空白迁移站，末站胜。
        let mut station: Option<(usize, usize)> = None;
        let mut pending = Some(first);
        loop {
            let (tok, consumed) = match pending.take() {
                Some(t) => t,
                None => {
                    let t = parser.next_token(color_disable, newline_disable);
                    byte_cursor += t.1;
                    t
                }
            };
            let tok_start_byte = byte_cursor - consumed;
            match tok {
                MarkupToken::End => {
                    // 文本耗尽：仅当行内有字符才产尾行（末行不裁不吞——
                    // d6e10 整串恰容分支无 d8d80/d8e40）。
                    if !row.is_empty() {
                        on_row(&MarkupRow {
                            source: MarkupRowSource::of(&row_src, row_src.len()),
                            chars: std::mem::take(&mut row),
                            width: pen + kern_cum,
                        });
                    }
                    return;
                }
                MarkupToken::LineBreak => {
                    // 显式断行结束当前行（空行也发射——行进索引面）；行内容
                    // 尾随空白裁（E-0224 事实④ d6e10 编排对断行行恒过 d8d80）。
                    {
                        let end = row.len();
                        emit_row(on_row, &mut row, &mut row_src, &mut pen, end);
                    }
                    lead_carry = None; // 显式断行：续行回基色。
                    if nowrap {
                        return;
                    }
                    continue 'rows; // → 行首吞除循环（色随行重启）。
                }
                MarkupToken::ColorSet(packed) => {
                    if !fixedcolor {
                        // E-0224 事实③：RGB 新值 + alpha 恒基色（ctx+0x2f 覆写）。
                        let mut c = unpack_markup_color(packed);
                        c[3] = base_color[3];
                        color = c;
                        cur_packed = Some(packed);
                    }
                    // FIXEDCOLOR：|c 惰性（FUN_6f0da870 &8 门内不更新色槽）。
                }
                MarkupToken::ColorReset => {
                    if !fixedcolor {
                        color = base_color; // 复位=基色（ctx+0x2c）。
                        cur_packed = None;
                    }
                }
                MarkupToken::Escape | MarkupToken::Char(_) => {
                    let ch = match tok {
                        MarkupToken::Escape => '|', // || → 单字面 '|'（返码 3）。
                        MarkupToken::Char(c) => c,
                        _ => unreachable!("上分支已分派"),
                    };
                    let advance = advance_of(ch);
                    // kernInto(当前字形)：相邻发射对（色码 token 不更新前字）。
                    let kern = match row.last() {
                        Some(prev) => kern_pair_e0234(prev.ch, ch),
                        None => 0.0,
                    };
                    if pen + kern_cum + kern + advance > max_width {
                        // 首超（预算=row+ch，E-0224 事实④ db5c0 非 CJK 顶部推进）。
                        if saw_space && !ch.is_whitespace() && !nowrap {
                            // 词首站回退：行=站前缀，解析器回拨至站、续行自
                            // 词首重扫（色态自基色重放）。
                            let (s_idx, s_byte) =
                                station.expect("saw_space ⇒ 行内已置过空白 ⇒ 站已记");
                            emit_row(on_row, &mut row, &mut row_src, &mut pen, s_idx);
                            parser.seek(s_byte);
                            byte_cursor = s_byte;
                            swallow_leading_ws = true;
                            lead_carry = cur_packed; // 续行携色（源切片面）。
                            continue 'rows;
                        }
                        // 硬切：预算含首超字符并入行（E-0224 事实④ 溢出分支零回退）；
                        // 尾随空白裁后发射，续行行首空白吞除门=bVar3（bVar3 假
                        // 时引擎无吞——d8e40 尾 `if (bVar3)` 门）。
                        kern_cum += kern;
                        row.push(MarkupRowChar {
                            ch,
                            color,
                            x: pen + kern_cum,
                            advance,
                        });
                        row_src.push(RowCharSrc {
                            start: tok_start_byte,
                            end: tok_start_byte + consumed,
                            lead: cur_packed,
                        });
                        pen += advance;
                        let swallow = saw_space || ch == ' ';
                        {
                            let end = row.len();
                            emit_row(on_row, &mut row, &mut row_src, &mut pen, end);
                        }
                        if nowrap {
                            return;
                        }
                        swallow_leading_ws = swallow;
                        lead_carry = cur_packed; // 续行携色（源切片面）。
                        continue 'rows;
                    }
                    // 放置（E-0224 事实④ d8e40 扫描态转录）。
                    if ch == ' ' {
                        saw_space = true; // bVar3：仅字面 0x20。
                    }
                    if ch.is_whitespace() && !prev_ws {
                        // 非空白→空白迁移站（站=ws 串首字符位，末站胜）。
                        station = Some((row.len(), tok_start_byte));
                    }
                    prev_ws = ch.is_whitespace();
                    kern_cum += kern;
                    row.push(MarkupRowChar {
                        ch,
                        color,
                        x: pen + kern_cum,
                        advance,
                    });
                    row_src.push(RowCharSrc {
                        start: tok_start_byte,
                        end: tok_start_byte + consumed,
                        lead: cur_packed,
                    });
                    pen += advance;
                }
            }
        }
    }
}

/// 断行行的**源切片行串**（`CTextArea` 行解析的行串成串单源，E-0325 增补三事实⑦／契约 C5
/// 消费刀）：按 [`markup_walk`] 同一走查断行后，逐行切出保留字符的原文区间；首字符色非
/// 基色时前置 `|cffRRGGBB`（区间起于首字符、行首色码在区间外）。
///
/// **宽断续行携色**：行框各自独立、无共享色态，续行以首字符色补前缀承接（E-0168② `|c`
/// 末色探针在 `FUN_6f0b6520` 的行串成串语义；增补三事实⑦「有前段 `FUN_6f0ceea0`／首段
/// `FUN_6f120634`」同向）；显式断行后回基色。此面**只供行串成串**——TEXTBLOCK 渲染的
/// 每行基色重启（[`markup_walk`] 的 `MarkupRowChar::color`，E-0111②）不受影响。
///
/// 行为等价：行串经 [`markup_walk`] 以同 `advance_of`／同 `max_width` 重走查为单行（词首站
/// 回退行；硬切行的首超字符在区间内——行框内再断属行框自身旗标面，不在本函数裁）。
/// 空行产空串。
pub fn markup_row_sources(
    text: &str,
    font_flags: u32,
    base_color: [f32; 4],
    max_width: f32,
    advance_of: &mut dyn FnMut(char) -> f32,
) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    {
        let mut on_row = |row: &MarkupRow| {
            let slice = &text[row.source.start..row.source.end];
            match row.source.lead_color {
                Some(packed) if !slice.is_empty() => {
                    out.push(format!("|cff{:06x}{slice}", packed & 0x00ff_ffff));
                }
                _ => out.push(slice.to_owned()),
            }
        };
        markup_walk(
            text,
            font_flags,
            base_color,
            max_width,
            advance_of,
            &mut on_row,
        );
    }
    out
}

/// 行发射辅助：`end` 前缀上界（全长=整行；词首站回退面=站前缀）+ 尾随空白
/// 裁（FUN_6f0d8d80：尾随 iswspace 串裁除，宽度随裁点收缩）；发射后清行、
/// pen 归零（行重启由调用方 `continue 'rows` 承载）。`src`＝与 `row` 同序的
/// 逐字符源记录（随 `row` 同步裁、同步清）。
fn emit_row(
    on_row: &mut dyn FnMut(&MarkupRow),
    row: &mut Vec<MarkupRowChar>,
    src: &mut Vec<RowCharSrc>,
    pen: &mut f32,
    end: usize,
) {
    let end = end.min(row.len());
    let mut keep = end;
    // d8d80 尾随空白裁：自尾向前裁尾随 iswspace 串。
    while keep > 0 && row[keep - 1].ch.is_whitespace() {
        keep -= 1;
    }
    let width = if keep == 0 {
        0.0
    } else {
        row[keep - 1].x + row[keep - 1].advance
    };
    let source = MarkupRowSource::of(src, keep);
    let chars: Vec<MarkupRowChar> = row.drain(..end).take(keep).collect();
    src.drain(..end);
    on_row(&MarkupRow {
        chars,
        width,
        source,
    });
    *pen = 0.0;
}

// ─────────────────────────
// kerning 对差值表（追加段，2026-11-15 E-0234⑦ 消费刀：FUN_6f0d8370 三槽
// 线性查表+FUN_6f0da870 发射循环 pair 语义——E-0224 未决 f 收口）
// ─────────────────────────

/// E-0234⑦ kerning 对差值三槽表（**DAT_6f95d6a0 直读字节**：Game.dll sha256
/// `e04d1716…d0c3a`〔E-0234 基线同档〕`.rdata` 节，VA 0x6f95d6a0→文件偏移
/// 0x95caa0，36 字节=3 条目×`{u32 key1, u32 key2, f32 value}` 小端，探针
/// `evidence/parsers/probe_e0234_kerntable.py`）。表内容=数字 `'1'`(0x31)
/// 与小写 `'l'`(0x6c) 相邻对 +1px——字形区分 kerning（字号链上限 ≤32 ⇒
/// key 域只能取字符码，E-0224②）。
pub const KERN_PAIR_TABLE_E0234: [(u32, u32, f32); 3] = [
    (0x31, 0x31, 1.0), // '1','1'
    (0x31, 0x6c, 1.0), // '1','l'
    (0x6c, 0x31, 1.0), // 'l','1'
];

/// kerning 对差值查表（E-0234⑦ FUN_6f0d8370 体转录：`DAT_6f95d6a0` 起三槽
/// 线性探查、条目 {key1,key2,value} stride 3 dword，`key1==ECX ∧ key2==EDX`
/// 命中返 value float、三槽皆 miss 返 0.0）。
///
/// **pair 语义**（调用站 0x6f0d7827 字节级：`mov ecx,esi`=FUN_6f0d76d0
/// param_1、`mov edx,[ebp+0xc]`=param_2；caller FUN_6f0da870 发射循环
/// `6f0d76d0(local_38=前一字形, local_50=当前字形)`+循环尾 `local_38=local_50`
/// ——e217a raw 在库）：kern 计入**当前**字形（发射当前字形 quad 前 pen +=
/// advance(前字)+kern(前字,当前字)）；色码/复位 token 不更新前字
/// （`local_38=local_50` 仅在字形分支尾）。键取 `char as u32` 码点对合。
pub fn kern_pair_e0234(prev: char, cur: char) -> f32 {
    let (k1, k2) = (prev as u32, cur as u32);
    for &(a, b, v) in &KERN_PAIR_TABLE_E0234 {
        if a == k1 && b == k2 {
            return v;
        }
    }
    0.0
}

/// 行内 kern 对差值施加（E-0234⑦ 消费链：FUN_6f0da870 逐发射字形笔位序
/// `x(c_i)=x(c_{i-1})+advance(c_{i-1})+kern(c_{i-1},c_i)` 的重建侧等价形）。
/// **2026-11-15 kern 感知刀迁移**：施加位由消费方行收集后处理迁入
/// [`markup_walk`] 本体（预算/断行/笔位一体 kern 感知=原版 db5c0 测宽同源
/// 口径）——后处理形态退役删除（防双施；kern 刀落码的消费注记同步更新）。

#[cfg(test)]
mod tests {
    use super::*;

    /// E-0096 C4：LANGID 旗标集合逐点 + 集合外负例（0x409 en-US 等）。
    #[test]
    fn locale_flag_set_membership() {
        for langid in LANGID_FLAG_SET {
            assert!(locale_flag(langid), "0x{langid:x} 应置旗标 1");
        }
        assert!(!locale_flag(0x409));
        assert!(!locale_flag(0x000));
        assert_eq!(LANGID_FLAG_SET, [0x404, 0x411, 0x412, 0x41e, 0x804]);
    }

    /// E-0096 终裁①：双槽回退与 locale 旗标无关（两态输出逐字段相等）。
    #[test]
    fn fallback_slots_are_locale_independent() {
        assert_eq!(fallback_slot_loads(false), fallback_slot_loads(true));
        let loads = fallback_slot_loads(false);
        assert_eq!(loads.len(), SLOT_COUNT);
        for (i, load) in loads.iter().enumerate() {
            assert_eq!(load.slot, i);
            assert_eq!(load.file, FRIZQT_TTF);
            assert_eq!(load.scale, SLOT_EFFECTIVE_SCALE);
            assert!(load.unconditional);
        }
        assert_eq!(
            SLOT_EFFECTIVE_SCALE,
            DEFAULT_SCALE_TABLE[0] * SLOT_SCALE_FACTOR
        );
        assert_eq!(SLOT_EFFECTIVE_SCALE, 0.012);
    }

    /// E-0096 终裁③缺位表达：空注册表查名无绑定；唯一绑定入口=外部填充。
    #[test]
    fn fresh_registry_is_unbound_and_only_external_fill_binds() {
        let mut reg = SimpleFontRegistry::new();
        assert_eq!(reg.lookup("MasterFont"), LookupOutcome::Unbound);
        assert_eq!(reg.lookup("EscMenuTextFont"), LookupOutcome::Unbound);
        assert!(reg.bindings().is_empty());
        assert_eq!(reg.slot_count(), 0);

        reg.bind_external("MasterFont", WAR3SKINS_DFST_PATH);
        assert_eq!(
            reg.lookup("MasterFont"),
            LookupOutcome::Bound {
                name: "MasterFont".into(),
                file: WAR3SKINS_DFST_PATH.into(),
            }
        );
        assert_eq!(reg.bindings()[0].origin, BindingOrigin::ExternalFill);
        // 绑定不改变回退链：FRIZQT 双槽装载仍无条件进行。
        assert_eq!(fallback_slot_loads(false), fallback_slot_loads(true));
    }

    /// E-0096 终裁③：war3skins 字体映射行消费面恒空；消费方全量恰 2 且均非字体行消费。
    #[test]
    fn war3skins_font_lines_have_no_consumer() {
        assert!(war3skins_font_line_consumers().is_empty());
        assert_eq!(WAR3SKINS_CONSUMERS.len(), WAR3SKINS_CONSUMER_COUNT);
        assert_eq!(WAR3SKINS_FONT_KEYS.len(), 6);
    }

    /// E-0096 C12：缓存键 `"%s-%d-%f"` 的 C printf 语义（%f 六位小数）；
    /// 键式＝RENDER-EV-99 事实④（`%d`＝EDX 旗标原值、`%f`＝字号 fraction÷0.6f
    /// 钳 ≤1.0）：0.01→0.016667、0.012→0.020000（e0096 L20「0.02×0.6」机械逆对合）。
    #[test]
    fn cache_key_matches_printf_semantics() {
        assert_eq!(cache_key("MasterFont", 0, 0.01), "MasterFont-0-0.016667");
        assert_eq!(
            cache_key(FRIZQT_TTF, 1, SLOT_EFFECTIVE_SCALE),
            "FRIZQT__.TTF-1-0.020000"
        );
    }

    /// E-0096 A6/A7：二进制侧字体名串在档面与配置侧独有键。
    #[test]
    fn binary_font_name_strings_match_adjudication() {
        let got: Vec<&str> = BINARY_FONT_NAME_STRINGS.iter().map(|(n, _)| *n).collect();
        assert_eq!(
            got,
            [
                "MasterFont",
                "MessageFont",
                "TextTagFont",
                "InfoPanelTextFont"
            ]
        );
        assert_eq!(CONFIG_ONLY_FONT_KEYS, ["EscMenuTextFont"]);
        // EscMenuTextFont 在 FDF 属性值全集内、不在二进制串面——两侧不矛盾。
        assert!(FDF_FONT_ATTR_VALUES.contains(&"EscMenuTextFont"));
    }

    /// E-0096 事实③：FUN_6f0280e0 体完整 948B；装载序步含 war3skins/[Skins] 与
    /// FontTexture 两步；尾段 SCREENCAP 标记在案。
    #[test]
    fn engine_init_steps_match_content_list() {
        assert_eq!(ENGINE_INIT_BODY_LEN, 948);
        let skins = ENGINE_INIT_STEPS
            .iter()
            .find(|s| s.va == WAR3SKINS_TXT_VA)
            .expect("war3skins 步在装载序内");
        assert_eq!(skins.target, SKINS_SECTION_LOADER_FN);
        let texture = ENGINE_INIT_STEPS
            .iter()
            .find(|s| s.va == 0x6f95_1c8c)
            .expect("FontTexture 步在装载序内");
        assert_eq!(texture.target, FONT_TEXTURE_READER_FN);
        assert!(ENGINE_INIT_STEPS.iter().any(|s| s.screencap_tail));
    }
}
