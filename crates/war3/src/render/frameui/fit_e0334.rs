//! E-0334 逐码点适配与测宽环（契约 C8／C9；2026-12-05 M-TEXT-2 纯消费写码窗）。
//!
//! 引擎域（像素）真字节转录，函数对位：
//! - 旗标重映射 [`flag_remap`]＝`FUN_6f17e9c0`（F1：逐位或、其余位丢）；
//! - 半元取整 [`scale_s`]＝`FUN_6f0d0310`（非斜体 `trunc(x×Y ± 0.5)`；斜体恒等）；
//! - 解析器 [`parse_token`]＝`FUN_6f0d8780`（返码 0=`|c` 色／1=`|r` 复位／2=行断／
//!   4=字形或字面 `|`；禁色/禁行断位回退字面；孤立 `\r` 码点 13、CRLF 码点 10——
//!   E-0111① 对合）；色出参＝`0xFFRRGGBB`（首对弃用、alpha 恒 FF）；
//! - 格式化 [`format_tokens`]＝`FUN_6f0cf4f0`（`(旗标&0x600)==0` 直通；否则色/复位
//!   token 在位 `0x200` 丢弃并计状态、行断 token 恒丢弃〔位 `0x400` 计状态〕）；
//! - 对步进 [`pair_step`]＝`FUN_6f0d76d0`＝`ceil(W(prev)+min(kern,0)×sc)+bonus`
//!   （非 CJK `W`＝min(advance, 取整宽)——E-0224 事实③⑤ 被 e0334 勘误候选 2 精化，
//!   **以本模块为准**；偏置表＝[`crate::font::markup::KERN_PAIR_TABLE_E0234`] 单源）；
//! - 等宽步进 [`nonprop_step`]＝`FUN_6f0d7870`（引擎位 0x10；h＝`+0x1b0`）；
//! - 适配环 [`fit_loop`]＝`FUN_6f0db5c0` →（count, used_w, 已消费字节）；
//! - 测宽环 [`measure_loop`]＝`FUN_6f0db920`（行宽＝Σ对步进＋末字宽、多行取最大、
//!   出参恒 ÷X——斜体不免除，勘误候选 2 第二支）；
//! - 包装体 [`fit_ui`]／[`measure_ui`]＝`FUN_6f17fa90`／`FUN_6f17fb90`（h÷0.6、
//!   max_w÷0.8 入引擎域；used_w×0.8 回 UI 域；`FUN_6f17fb90` 旗标经重映射）；
//! - 视口 [`viewport_xy`]＝`FUN_6f0cf660`（X＝d−b、Y＝c−a；零尺寸→常量
//!   0x6f95d530={0,0,480,640} ⇒ 640×480）。
//!
//! 运算次序＝`evidence/parsers/probe_e0334_menu_text_fonts_emu.py` 读码模型逐式
//! （343/343 真字节全等对拍在案）；验收向量＝`evidence/summaries/
//! e0334-menu-text-fonts-emu.txt`（套件 `menu_text_e0334` 机械解析该档逐条位级
//! 比对——used_w/宽按 f32 位模式、容纳字数/已消费字节按整数）。
//!
//! 精度承载（E-0334 未决⑥ 沿留的具名面）：预算式 `((max_w×X)×px)÷s＋1.0` 的
//! 除/加两条 x87 指令走 80 位扩展精度（64 位有效数、最近偶数舍入）——
//! [`round_sig`]/[`round_norm`] 按有理数精确仿真；其余乘加按 f32 逐指令舍入。
//! NaN/±inf 与 `max_w≤0` 除零走 CRT `_except1`，未建模（定义域外，不猜）。
//!
//! 度量源抽象 [`GlyphTable`]＝真字体适配的接缝（E-0334 未决④⑤：GLYPHBITMAPDATA
//! 生成侧与 kern 包装带真体沿留——本模块不冒充真字体度量）。

/// 字形度量源（引擎 `CGxFont+0x38` 字形位图表＋kern 查表的承载形）。
pub trait GlyphTable {
    /// 字形条目（`GLYPHBITMAPDATA`）：`Some((取整宽 u32〔+0x28〕, advance f32〔+0x34〕))`
    /// ——f32 半语义＝advance.x（FONT-EV4 定谳，勘正旧「原宽」标签）；
    /// `None`＝无条目（或位图数据指针 0——e0334 F9 `ZAZ` 向量支：不计宽、不计数、
    /// 不成为前字）。
    fn entry(&self, ch: u32) -> Option<(u32, f32)>;
    /// kerning 字距（`6f7c1980`×2＋`6f7c1ac0` 门；**只取负值**——取负门在
    /// [`pair_step`] 内，此处返原值）。
    fn kern(&self, prev: u32, cur: u32) -> f32;
}

/// 字形对偏置（`FUN_6f0d8370` 查表 `0x6f95d6a0`——E-0234⑦ 表单源直用）。
fn bonus(prev: u32, cur: u32) -> f32 {
    for &(a, b, v) in &crate::font::markup::KERN_PAIR_TABLE_E0234 {
        if a == prev && b == cur {
            return v;
        }
    }
    0.0
}

// ─────────────────────────────────────────────────────────────────────────────
// F1 旗标重映射 / F3 半元取整 / F4 视口
// ─────────────────────────────────────────────────────────────────────────────

/// FDF 位→引擎位重映射表（`FUN_6f17e9c0`；F1 向量逐条在套件）。
pub const FLAG_REMAP: [(u32, u32); 9] = [
    (0x100, 1),
    (0x200, 4),
    (0x400, 8),
    (0x800, 0x10),
    (0x40, 2),
    (0x1000, 0x200),
    (0x2000, 0x400),
    (0x4000, 0x800),
    (0x8000, 0x1000),
];

/// `FUN_6f17e9c0`：逐位或重映射，其余位丢弃。
pub fn flag_remap(flags: u32) -> u32 {
    let mut out = 0;
    for &(i, o) in &FLAG_REMAP {
        if flags & i != 0 {
            out |= o;
        }
    }
    out
}

/// `FUN_6f0d0310(ecx=斜体位, x)`：非斜体＝`trunc(x×Y ± 0.5)` 半元舍入取整
/// （符号原语：x<0 取 −0.5 否则 +0.5）；斜体＝恒等。
pub fn scale_s(italic: bool, h: f32, y: f32) -> f32 {
    if italic {
        return h;
    }
    let v = y * h;
    let sign = if v < 0.0 { -0.5 } else { 0.5 };
    let rounded = v + sign;
    (rounded as i32) as f32
}

/// 零尺寸回退常量 `0x6f95d530={0,0,480,640}` 的 X/Y（F4）。
pub const VIEWPORT_DEFAULT: [f32; 4] = [0.0, 0.0, 480.0, 640.0];

/// `FUN_6f0cf660` 的取数形：设备矩形 `(a,b,c,d)` → `(X=d−b, Y=c−a)`；零尺寸取
/// [`VIEWPORT_DEFAULT`] ⇒ `(640, 480)`。
pub fn viewport_xy(rect: [f32; 4]) -> (f32, f32) {
    let (a, b, c, d) = (rect[0], rect[1], rect[2], rect[3]);
    let x = d - b;
    let y = c - a;
    if x == 0.0 || y == 0.0 {
        let r = VIEWPORT_DEFAULT;
        (r[3] - r[1], r[2] - r[0])
    } else {
        (x, y)
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// x87 扩展精度（64 位有效数、最近偶数）仿真——仅预算式 fdivr/fadd 两条
// ─────────────────────────────────────────────────────────────────────────────

/// `value = mant × 2^exp` 的有效数规整到 `bits` 位（最近偶数）；返回规整后
/// `(mant, exp)`。`mant` 非零；结果 mantissa 恰 `bits` 位或更少（值小时）。
fn round_norm(mant: i128, exp: i32, bits: u32) -> (i128, i32) {
    debug_assert!(mant != 0);
    let neg = mant < 0;
    let m = mant.unsigned_abs();
    let bm = 128 - m.leading_zeros(); // 有效位数
    if bm <= bits {
        let m = m << (bits - bm);
        return (
            if neg { -(m as i128) } else { m as i128 },
            exp - (bits - bm) as i32,
        );
    }
    let drop = bm - bits;
    let lost = m & ((1u128 << drop) - 1);
    let mut q = m >> drop;
    // 最近偶数：丢掉部分 > 半位 → 进一；恰半位且保留位奇 → 进一。
    let half = 1u128 << (drop - 1);
    if lost > half || (lost == half && q & 1 == 1) {
        q += 1;
        // 进位可能重新超 bits 位（如 0b111..+1）——此时再右移一位（丢 0，偶舍）。
        if 128 - q.leading_zeros() > bits {
            let lost2 = q & 1;
            q >>= 1;
            debug_assert!(lost2 == 0, "round carry lost bit must be zero");
            return (
                if neg { -(q as i128) } else { q as i128 },
                exp + drop as i32 + 1,
            );
        }
    }
    (
        if neg { -(q as i128) } else { q as i128 },
        exp + drop as i32,
    )
}

/// `value = num/den × 2^exp` 的 64 位有效数最近偶数舍入（x87 扩展精度仿真，
/// probe `_round_sig(…, 64)` 等价形）。定点到 [2^63, 2^64) 后取整；正定标走
/// 逐位长除（余数 < den ⇒ 每步左移不溢出），负定标（值已超 64 位）走右移
/// 丢位＋丢位部分并入舍入判定（域内 s ≤ 数位）。
fn round_sig(num: i128, den: i128, exp: i32) -> (i128, i32) {
    debug_assert!(num > 0 && den > 0);
    let bits = |mut v: i128| -> i32 {
        let mut n = 0;
        while v > 0 {
            n += 1;
            v >>= 1;
        }
        n
    };
    // e0 = floor(log2(num/den))：bit-length 估值 + 有界比较校正。
    let (bn, bd) = (bits(num), bits(den));
    let mut e0 = bn - bd;
    for _ in 0..3 {
        let ord = if e0 >= 0 {
            num.cmp(&(den << e0 as u32))
        } else {
            (num << (-e0) as u32).cmp(&den)
        };
        if ord == std::cmp::Ordering::Less {
            e0 -= 1;
        } else {
            // 2^(e0+1) ≤ num/den 检查（移位溢出界内才可比较；越界 ⇒ den×2^(e0+1)
            // 已超 num 域，直接收束）。
            let d2 = ((e0 + 1) + bd <= 126).then(|| den << (e0 + 1) as u32);
            if let Some(d2v) = d2 {
                if num >= d2v {
                    e0 += 1;
                    continue;
                }
            }
            break;
        }
    }
    let t = 63 - e0; // num/den × 2^t ∈ [2^63, 2^64)
    let nb = bits(num);
    let (mut q, r) = if t >= 0 {
        // 逐位长除：a = num × 2^t（虚拟）——num 的位放在 [t, t+nb)，t 个低位补零；
        // 余数 < den ⇒ 每步左移不溢出。
        let total_bits = nb + t;
        let mut q = 0i128;
        let mut rem = 0i128;
        for i in (0..total_bits).rev() {
            rem <<= 1;
            if i >= t {
                let src = (i - t) as u32;
                if src < nb as u32 && (num >> src) & 1 != 0 {
                    rem |= 1;
                }
            }
            if rem >= den {
                rem -= den;
                q |= 1i128 << i;
            }
        }
        (q, rem)
    } else {
        let s = (-t) as u32;
        debug_assert!(s <= 8, "round_sig negative shift beyond domain");
        let a = num >> s;
        (a / den, a % den)
    };
    // 最近偶数：frac = (r×2^s′ + lost)/(den×2^s′) 与 1/2 比较（t≥0 时丢位 0）。
    let lost = if t >= 0 {
        0i128
    } else {
        num & ((1i128 << (-t) as u32) - 1)
    };
    let s: u32 = if t >= 0 { 0 } else { (-t) as u32 };
    let lhs = (r << s) + lost; // 分子（×2）
    let rhs = den << s;
    let twice = lhs * 2;
    if twice > rhs || (twice == rhs && q & 1 == 1) {
        q += 1;
    }
    (q, exp - t)
}

/// 有理数 `(mant, exp)`（值＝mant×2^exp）转 f32：mant 已规整 ≤24 位（f64 内
/// 精确）、2^exp 幂精确、乘积无舍入 → 恒等 f32（probe `f32fr`＝
/// `f32(float(_round_sig(fr,24)))` 同形——先 24 位规整再精确转换）。
fn rat_to_f32(mant: i128, exp: i32) -> f32 {
    debug_assert!(
        mant.abs() < (1i128 << 24),
        "mantissa must be pre-rounded to 24 bits"
    );
    let m = mant as f64;
    // 2^exp 精确域：exp ∈ [-1022, 1023]；域外＝定义域外（未决⑥），饱和承载。
    let pow2 = if exp > 1023 {
        f64::INFINITY
    } else if exp < -1022 {
        0.0
    } else {
        f64::from_bits(((exp + 1023) as u64) << 52)
    };
    (m * pow2) as f32
}

/// 预算式＝`FUN_6f7712e0(((max_w×X)×px)÷s＋1.0)`：两次 mulss 取 f32；
/// fdivr/fadd 走 x87 扩展精度（64 位有效数最近偶数）后 fstp 取 f32；再截断。
pub fn budget_of(max_w: f32, px: f32, s: f32, x: f32) -> i32 {
    let prod = (x * max_w) * px;
    // f32 → 有理数（mantissa×2^exp，mantissa ≤ 2^24）。
    let rat = |v: f32| -> (i128, i32) {
        let b = v.to_bits();
        let neg = b >> 31 != 0;
        let re = ((b >> 23) & 0xFF) as i32;
        let m = (b & 0x7F_FFFF) as i128;
        let (m, e) = if re == 0 {
            (m, -149) // 次正规：m × 2^-149
        } else {
            (m | 0x80_0000, re - 127 - 23)
        };
        (if neg { -m } else { m }, e)
    };
    let (pn, pe) = rat(prod);
    let (sn, se) = rat(s);
    if sn == 0 {
        // 定义域外（s=0/除零走 CRT _except1）——未决⑥未建模；饱和承载＝
        // 巨额预算（全部容纳），与引擎 inf→截断不定值不冒充同值。
        return i32::MAX;
    }
    if pn == 0 {
        // prod==0（max_w==0 等）：0/s＋1.0＝1（fadd 精确）→ trunc＝1。
        return 1;
    }
    // (pn×2^pe)/(sn×2^se) = (pn/sn)×2^(pe−se)
    let (qm, qe) = round_sig(pn, sn, pe - se);
    if qe > 62 {
        // 域外饱和（值 ≳ 2^62，见上）。
        return i32::MAX;
    }
    // +1（精确有理和）：qm×2^qe + 1
    let (an, ad, ae) = if qe >= 0 {
        ((qm << qe as u32) + 1, 1, qe)
    } else {
        let p = 1i128 << qe.unsigned_abs();
        (qm + p, p, 0)
    };
    let (qn, qe2) = round_sig(an, ad, ae);
    // fstp 取 f32：64 位规整 → 24 位规整 → 精确转换。
    let (m24, e24) = round_norm(qn, qe2, 24);
    let v = rat_to_f32(m24, e24);
    v as i32
}

// ─────────────────────────────────────────────────────────────────────────────
// F5 解析器 / F6 格式化
// ─────────────────────────────────────────────────────────────────────────────

/// 解析器返码（`FUN_6f0d8780` EAX）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Token {
    /// 0＝`|c`/`|C`＋8 位十六进制色（消费 10；色出参 `0xFFRRGGBB`；码点出参
    /// ＝标签字母本身）。
    Color(u32),
    /// 1＝`|r`/`R` 复位（消费 2；载荷＝标签字母码点出参）。
    Reset(u32),
    /// 2＝行断（裸 `\n` 码点 10、`\r\n` 消费 2 码点 10、孤立 `\r` 码点 13、
    /// `|n`/`|N`；消费见载荷）。
    Break(u32),
    /// 4＝字形或字面 `|`（UTF-8 解码码点）。
    Glyph(u32),
}

/// `FUN_6f0d8780(串, …, 禁色, 禁行断, 余长)` 读码模型：返回 `(令牌, 消费字节)`。
///
/// - 禁色位→`|c`/`|r` 回退字面；禁行断位→`|n`/`|N` 回退字面（裸换行不受限）；
/// - `|c` 需全 8 位十六进制合法（`strtol` 逐对、`*end==0`）且余长 ≥10；
/// - UTF-8 解码（`FUN_6f0501a0` 形）：lead 掩码→续字节低 6 位级联（不校验续
///   字节合法性——与真体同形）。
pub fn parse_token(data: &[u8], nocolor: bool, nobreak: bool, remaining: usize) -> (Token, usize) {
    let b0 = data[0];
    if b0 == 0x0A {
        return (Token::Break(10), 1);
    }
    if b0 == 0x0D {
        if data.get(1) == Some(&b'\n') {
            return (Token::Break(10), 2);
        }
        return (Token::Break(13), 1);
    }
    if b0 != b'|' {
        let n = if b0 < 0x80 {
            1
        } else if b0 < 0xE0 {
            2
        } else if b0 < 0xF0 {
            3
        } else {
            4
        };
        let n = n.min(data.len());
        let masks: [u8; 4] = [0x7F, 0x1F, 0x0F, 0x07];
        let mut cp = (b0 & masks[n - 1]) as u32;
        for c in &data[1..n] {
            cp = (cp << 6) | (c & 0x3F) as u32;
        }
        return (Token::Glyph(cp), n);
    }
    let hex_ok = data.len() >= 10 && data[2..10].iter().all(|c| c.is_ascii_hexdigit());
    match data.get(1) {
        Some(&c) if (c == b'c' || c == b'C') && !nocolor && hex_ok && remaining >= 10 => {
            // 色出参＝FUN_6f029c80(0xff, 第 2 对, 第 3 对, 第 4 对)＝0xFF<<24|R<<16|G<<8|B
            // （首对弃用；成对 strtol 十六进制）。
            let pair = |i: usize| -> u32 {
                let hi = (data[i] as char).to_digit(16).unwrap_or(0);
                let lo = (data[i + 1] as char).to_digit(16).unwrap_or(0);
                (hi << 4) | lo
            };
            // 首对弃用（摘要 F5 色出参：第 2/3/4 对=R/G/B）。
            let r = pair(4);
            let g = pair(6);
            let b = pair(8);
            (Token::Color(0xFF00_0000 | r << 16 | g << 8 | b), 10)
        }
        Some(&c) if (c == b'r' || c == b'R') && !nocolor => (Token::Reset(c as u32), 2),
        Some(&c) if (c == b'n' || c == b'N') && !nobreak => (Token::Break(c as u32), 2),
        _ => (Token::Glyph(0x7C), 1),
    }
}

/// `FUN_6f0cf4f0(串, 余长, (旗标, buf, 容量, &状态))` 读码模型：
/// `(旗标 & 0x600)==0` → `None`（原串直通，buf 不写）；否则逐 token 改写：
/// 色/复位 token 在旗标 `0x200` 置位时丢弃并计状态（未置位照抄）、行断 token
/// 恒丢弃（旗标 `0x400` 置位时计状态）、其余照抄。返回 `(改写后字节, 状态计数)`。
pub fn format_tokens(data: &[u8], flags: u32) -> Option<(Vec<u8>, u32)> {
    if flags & 0x600 == 0 {
        return None;
    }
    let drop_color = flags & 0x200 != 0;
    let count_break = flags & 0x400 != 0;
    let mut out = Vec::with_capacity(data.len());
    let mut status = 0u32;
    let mut pos = 0usize;
    while pos < data.len() {
        let (tok, n) = parse_token(&data[pos..], false, false, data.len() - pos);
        match tok {
            Token::Color(_) | Token::Reset(_) => {
                if drop_color {
                    status += 1;
                } else {
                    out.extend_from_slice(&data[pos..pos + n]);
                }
            }
            Token::Break(_) => {
                if count_break {
                    status += 1;
                }
            }
            Token::Glyph(_) => out.extend_from_slice(&data[pos..pos + n]),
        }
        pos += n;
    }
    Some((out, status))
}

// ─────────────────────────────────────────────────────────────────────────────
// F7/F8 对步进
// ─────────────────────────────────────────────────────────────────────────────

/// `FUN_6f0d76d0(字体,(prev,cur))`＝`ceil(W(prev)＋min(kern,0)×sc)＋bonus(prev,cur)`。
///
/// `W(p)`＝CJK→advance；非 CJK→min(advance, 取整宽)（e0334 勘误候选 2 精化
/// E-0224③⑤；条目 f32 半语义＝advance.x，FONT-EV4 勘正旧「原宽」标签）；
/// `prev` 无条目→`W=0`；`prev==0`（无前字）→0（调用方门，与引擎 `prev≠0` 门同形）。
pub fn pair_step(t: &dyn GlyphTable, cjk: bool, sc: f32, prev: u32, cur: u32) -> f32 {
    if prev == 0 {
        return 0.0;
    }
    let w_prev = match t.entry(prev) {
        Some((wi, wf)) => {
            if cjk {
                wf
            } else {
                wf.min(wi as f32)
            }
        }
        None => 0.0,
    };
    let k = t.kern(prev, cur);
    let kneg = if k < 0.0 { k } else { 0.0 };
    let v = (kneg * sc) + w_prev;
    v.ceil() + bonus(prev, cur)
}

/// `FUN_6f0d7870(字体,(prev,cur))` 等宽步进（引擎位 0x10）：任一字形无条目→0；
/// `wf`＝条目 f32＝advance.x（FONT-EV4 勘正旧「原宽」标签）；`h`＝`+0x1b0`；
/// `a=trunc(wf(prev)×sc)≥h→h`；否则 `e=h−a` 取偶、`edi=h−e/2`；
/// `b=trunc(wf(cur)×sc)≥h→edi`；否则 `r=h−b`：偶→`r/2＋edi`、奇→`(r−1)/2＋edi`。
pub fn nonprop_step(t: &dyn GlyphTable, sc: f32, px_1b0: f32, prev: u32, cur: u32) -> f32 {
    let (Some((_, wfp)), Some((_, wfc))) = (t.entry(prev), t.entry(cur)) else {
        return 0.0;
    };
    let h = px_1b0 as i32;
    let a = (wfp * sc) as i32;
    if a as f32 >= px_1b0 {
        return px_1b0;
    }
    let mut e = h - a;
    if e & 1 != 0 {
        e -= 1;
    }
    let b = (wfc * sc) as i32;
    let edi = h - (e >> 1);
    if b as f32 >= px_1b0 {
        return edi as f32;
    }
    let r = h - b;
    if r & 1 != 0 {
        (((r - 1) >> 1) + edi) as f32
    } else {
        ((r >> 1) + edi) as f32
    }
}

fn step_of(
    t: &dyn GlyphTable,
    cjk: bool,
    sc: f32,
    px_1b0: f32,
    prev: u32,
    cur: u32,
    nonprop: bool,
) -> f32 {
    if prev == 0 {
        return 0.0;
    }
    if nonprop {
        nonprop_step(t, sc, px_1b0, prev, cur)
    } else {
        pair_step(t, cjk, sc, prev, cur)
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// F9 适配环 FUN_6f0db5c0 / F10 测宽环 FUN_6f0db920
// ─────────────────────────────────────────────────────────────────────────────

/// 适配环入参（`FUN_6f0db5c0(字体, 串, (h, max_w, 长度, &used_w, 前字初值, 旗标,
/// &已消费字节))` 栈形）。
#[derive(Debug, Clone, Copy)]
pub struct FitArgs {
    /// 行高（引擎域 y 单位；0 → 缺省 `px_1b0/Y`——**非斜体门**，与测宽环不同）。
    pub h: f32,
    /// 折行预算宽（引擎域 x 单位）。
    pub max_w: f32,
    /// 参与长度（字节；`None`＝全串）。
    pub len: Option<usize>,
    /// 前字初值（`sizekey = trunc(px_a4 × 前字初值)`；`FUN_6f2a2540` 调用形＝0.0）。
    pub prev0: f32,
    /// 引擎旗标（斜体 `0x80`／禁色 `0x800`／禁行断 `0x1000`／等宽 `0x10`／
    /// FIXEDSIZE 位 `0x4`）。
    pub flags: u32,
}

/// 适配环结果（容纳字数、`used_w`（引擎域；斜体不 ÷X）、已消费字节）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FitResult {
    pub count: u32,
    pub used_w: f32,
    pub consumed: usize,
}

/// `FUN_6f0db5c0` 逐码点适配环（模型逐式；cjk＝`DAT_6fbbd35c`，x/y＝视口）。
pub fn fit_loop(
    t: &dyn GlyphTable,
    cjk: bool,
    px_a4: f32,
    px_1b0: f32,
    sc: f32,
    x: f32,
    y: f32,
    data: &[u8],
    a: &FitArgs,
) -> FitResult {
    let ln = a.len.unwrap_or(data.len());
    let italic = a.flags & 0x80 != 0;
    let mut h = a.h;
    if !italic && (h == 0.0 || a.flags & 4 != 0) {
        h = px_1b0 / y;
    }
    let s = scale_s(italic, h, y);
    let budget = budget_of(a.max_w, px_a4, s, x);
    let sizekey = (px_a4 * a.prev0) as i32;
    let mut pos = 0usize;
    let mut rem = ln;
    let mut prev = 0u32;
    let mut first = 0i32;
    let mut acc = 0.0f32;
    let mut wlast = 0.0f32;
    let mut count = 0u32;
    while rem != 0 && pos < data.len() {
        let (tok, n) = parse_token(
            &data[pos..],
            a.flags & 0x800 != 0,
            a.flags & 0x1000 != 0,
            rem,
        );
        rem -= n;
        if !cjk {
            pos += n;
        }
        match tok {
            Token::Glyph(ch) => {
                if let Some((wi, wf)) = t.entry(ch) {
                    let kern = step_of(t, cjk, sc, px_1b0, prev, ch, a.flags & 0x10 != 0);
                    let sf = (sizekey * first) as f32;
                    wlast = if cjk { wf } else { wi as f32 };
                    if (kern + acc) + sf + wlast > budget as f32 {
                        if cjk && first == 0 {
                            pos += n;
                        }
                        break;
                    }
                    prev = ch;
                    count += 1;
                    first = 1;
                    acc = (sf + kern) + acc;
                }
            }
            Token::Break(_) => {
                if cjk {
                    pos += n;
                }
                break;
            }
            Token::Color(_) | Token::Reset(_) => {}
        }
        if cjk {
            pos += n;
        }
    }
    let total = ((wlast + acc).ceil()) as f32;
    let used = total * (s / px_a4);
    FitResult {
        count,
        used_w: if italic { used } else { used / x },
        consumed: pos,
    }
}

/// 测宽环入参（`FUN_6f0db920(字体, 串, (长度, h, &宽, 间距缩放, 旗标))` 栈形）。
#[derive(Debug, Clone, Copy)]
pub struct MeasureArgs {
    /// 行高（引擎域；0 或旗标位 `0x4` → `px_1b0/Y`——**无斜体例外**）。
    pub h: f32,
    /// 间距缩放（槽 66 调用恒 0）。
    pub spacing: f32,
    pub len: Option<usize>,
    pub flags: u32,
}

/// `FUN_6f0db920` 测宽环：行宽＝Σ对步进(prev,cur)＋末字宽、多行取最大；出参＝
/// 行宽 ×s÷px_a4 ÷X（**恒除 X**，斜体不免除——勘误候选 2）；无 ceil。
pub fn measure_loop(
    t: &dyn GlyphTable,
    cjk: bool,
    px_a4: f32,
    px_1b0: f32,
    sc: f32,
    x: f32,
    y: f32,
    data: &[u8],
    a: &MeasureArgs,
) -> f32 {
    let ln = a.len.unwrap_or(data.len());
    let italic = a.flags & 0x80 != 0;
    let mut h = a.h;
    if h == 0.0 || a.flags & 4 != 0 {
        h = px_1b0 / y;
    }
    let s = scale_s(italic, h, y);
    let sizekey = (px_a4 * a.spacing) as i32;
    let mut pos = 0usize;
    let mut rem = ln;
    let mut cur = 0.0f32;
    let mut mx = 0.0f32;
    let mut wlast = 0.0f32;
    let mut prev = 0u32;
    let mut first = 0i32;
    while rem != 0 && pos < data.len() {
        let (tok, n) = parse_token(
            &data[pos..],
            a.flags & 0x800 != 0,
            a.flags & 0x1000 != 0,
            rem,
        );
        pos += n;
        rem -= n;
        match tok {
            Token::Glyph(ch) => {
                if let Some((wi, wf)) = t.entry(ch) {
                    let kern = step_of(t, cjk, sc, px_1b0, prev, ch, a.flags & 0x10 != 0);
                    let sf = (sizekey * first) as f32;
                    wlast = if cjk { wf } else { wi as f32 };
                    cur = (sf + kern) + cur;
                    prev = ch;
                    first = 1;
                }
            }
            Token::Break(_) => {
                mx = mx.max(wlast + cur);
                cur = 0.0;
                wlast = 0.0;
            }
            Token::Color(_) | Token::Reset(_) => {}
        }
    }
    let total = mx.max(wlast + cur);
    total * (s / px_a4) / x
}

// ─────────────────────────────────────────────────────────────────────────────
// F11 包装体 FUN_6f17fa90 / FUN_6f17fb90
// ─────────────────────────────────────────────────────────────────────────────

/// `FUN_6f17fa90(柄, 串, (h, max_w, 长度, &used_w, 前字初值, 旗标))`：h÷0.6、
/// max_w÷0.8 入引擎域 → 适配环 → 返回容纳字数，`used_w×0.8` 回 UI 域。
/// `FUN_6f2a2540` 调用形＝旗标 `0x800`、前字初值 `0.0`（E-0331 Q11 对合）。
#[allow(clippy::too_many_arguments)]
pub fn fit_ui(
    t: &dyn GlyphTable,
    cjk: bool,
    px_a4: f32,
    px_1b0: f32,
    sc: f32,
    x: f32,
    y: f32,
    data: &[u8],
    h_ui: f32,
    max_w_ui: f32,
    len: Option<usize>,
    prev0: f32,
    flags: u32,
) -> (u32, f32) {
    let args = FitArgs {
        h: h_ui / 0.6,
        max_w: max_w_ui / 0.8,
        len,
        prev0,
        flags,
    };
    let r = fit_loop(t, cjk, px_a4, px_1b0, sc, x, y, data, &args);
    (r.count, r.used_w * 0.8)
}

/// `FUN_6f17fb90(柄, 串, (长度, h, &宽, 间距缩放, 旗标))`：`*宽` 清零 → h÷0.6 →
/// 旗标经重映射 → 测宽环 → `*宽×0.8`。槽 66 调用（间距缩放 0、FDF 旗标
/// `0xC000`→引擎 `0x800|0x1000`）的等价形。
#[allow(clippy::too_many_arguments)]
pub fn measure_ui(
    t: &dyn GlyphTable,
    cjk: bool,
    px_a4: f32,
    px_1b0: f32,
    sc: f32,
    x: f32,
    y: f32,
    data: &[u8],
    h_ui: f32,
    spacing: f32,
    len: Option<usize>,
    fdf_flags: u32,
) -> f32 {
    let args = MeasureArgs {
        h: h_ui / 0.6,
        spacing,
        len,
        flags: flag_remap(fdf_flags),
    };
    measure_loop(t, cjk, px_a4, px_1b0, sc, x, y, data, &args) * 0.8
}
