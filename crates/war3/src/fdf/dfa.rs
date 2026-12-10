//! 原版 FrameDef 词法器状态机（`FUN_6f06d6d0`）表驱动转录——`fdf::dfa`。
//!
//! 与 [`super::lexer`]（语料归纳词法，E-0010/E-0023 面）不同，本模块按原版冻结档
//! 的七张 DFA 表逐值转录，语义以证据为准：
//!
//! - **E-0050**（七表物理面）：A/B/C/D/E/F/G 的 RVA、项数、非零计数与值域，
//!   [`Dfa::from_pe`] 按 [`TABLE_*_RVA`] 切片装载；表全在 `.data` 文件后备段。
//! - **E-0086**（契约闭合，推进规则）：转移（伪码 70-76 行锚）`idx = F[s] + ch`，
//!   合法 iff `idx < 0xa97 && D[idx] == s`，新态 `C[idx]`；非法走 `E[s]` default
//!   失败链，至失败态 [`FAIL_STATE`] 终止——双数组 trie + default 链（Aho-Corasick
//!   形）。接受（伪码 91-92 行锚）：`B[s] < B[s+1]` **相邻窗**，描述符
//!   `A[B[s]]` 低 9 位 = 类 id（[`CLASS_MASK`]）。token 阶梯恰 232 case：
//!   9..0x1c→0x103..0x116 线性；0x1d..0x37 返字节自身（单字符运算符 token）；
//!   0x38..0x10b→0x117..0x1ea 线性除 [`LADDER_SWAP_POINTS`] 7 个交换点；
//!   特判 3=注释（无 token）/4=串 0x102/5·6·7→0x100/8→0x101/**0·1·2 无 token**
//!   （default 分支：span 消费后回 `LAB_6f06d6f7` 重扫，不返回 token——E-0187
//!   对账定案，见下条）。
//!   66 档全语料验证锚（总 token 73972、字典覆盖关键字 7232 处零失配、154 名
//!   DFA→token→字典名 100% 回环、死点 30 处全归因）在 tests/fdf_dfa_e0086.rs。
//! - **E-0187 对账（2026-12-10）**：`cmp 0x100/0x101` 六站**不是**类 0/1 过滤
//!   比较——`0x6f07f8c6/8d5` 在 `FUN_6f07f8b0` ReadFloat 比 NextValue 返回的
//!   token（0x101 浮点直采／0x100 整数转 float）、`0x6f07fdc0` 在 TokenName 比
//!   token 名表边界（`<0x100` 短表）、`0x6f07fbd6/0x6f07fc29` 在整型值读取体比
//!   token 0x100、`0x6f0783f6` 是容量分桶助手的尺寸参数。故 **0x100/0x101 是
//!   字面量类型 token**（E-0085 ReadFloat／E-0100 RD_RAW·TokenName 消费互证），
//!   空白/行注释/BOM 的过滤发生在词法器 default 分支（不出 token），不在解析器层。
//! - **E-0014**：`FUN_6f06d6d0` 伪码在库 raw（阶梯与转移规则的解析源）。
//! - **E-0079**（字典布局）：`.rdata` 0x6f958634 起 78 条 × 24B × 3 槽
//!   `{名指针@+j*8, 列值@+j*8+4}`，**列值 = 词法 token + 1**（即
//!   token(名@槽j) = 列值 − 1）。E-0086 的 `{名1, T, 名2}` 读法是本布局前三
//!   字段的局部视图（T=槽 0 列值），字节级相容：名 2 的列值 = T+1（全表列值
//!   0x101..0x1ea 严格连续），故 E-0086 三角「名 1=T−1、名 2=T」成立。
//!
//! **未证处不实现**（E-0086 未决，本转录按登记重构口径处理并在下文注明）：
//! - 类 3（`/*` opener）只消费 span 不出 token；**注释体跳段 `FUN_6f06d610`
//!   未复刻**——注释体按普通 token 走查（与登记重构同口径，语料级为噪声）；
//! - 死点（无接受态字节）= 原版虚表 +8 未知字符回调路径，按跳 1 字节重构
//!   （66 档 30 死点全部归因于 GlobalStrings.fdf 内嵌引号提前收串）；
//! - 起点恒根态 0：运行时起点表 0x6fbb8c08 第二槽真值未证，154 关键字 + 66 档
//!   全消费反证支持恒 0；
//! - `desc>>9` 回退数位图走查对本档表集为**死代码**（max(A)=0x10b < 0x200），
//!   不实现；「回扫最近接受态」即唯一执行路径；
//! - 类 0/1/2 的 span 仍由 [`Dfa::tokenize`] 列出（E-0086/E-0091 计数口径），但
//!   它们**不出 token**（原版 default 分支重扫）；解析器前端切换归 [`super::frontend`]。

use crate::pe::PeImage;

/// A 表 RVA：token 描述池（E-0050，1980 u32）。
pub const TABLE_TOKEN_DESC_RVA: u32 = 0xB5_9910;
/// B 表 RVA：接受区间对（按状态单索引，E-0050，1780 u32）。
pub const TABLE_ACCEPT_RVA: u32 = 0xB5_B7F0;
/// C 表 RVA：DFA next（E-0050，2712 u32）。
pub const TABLE_NEXT_RVA: u32 = 0xB5_D3C0;
/// D 表 RVA：DFA check（E-0050，2712 u32）。
pub const TABLE_CHECK_RVA: u32 = 0xB5_FE20;
/// E 表 RVA：DFA default 失败链（E-0050，1780 u32）。
pub const TABLE_DEFAULT_RVA: u32 = 0xB6_2880;
/// F 表 RVA：DFA 行基址（E-0050，1779 u32）。
pub const TABLE_ROWBASE_RVA: u32 = 0xB6_4450;
/// G 表 RVA：接受位掩码（E-0050，8B = `01 02 04 08 10 20 40 80`）。
pub const TABLE_ACCEPT_MASK_RVA: u32 = 0xB6_601C;

/// A 表项数（E-0050）。
pub const TOKEN_DESC_COUNT: usize = 1980;
/// B 表项数（E-0050）。
pub const ACCEPT_COUNT: usize = 1780;
/// C 表项数 = 装包界 [`PACK_BOUND`] + 1 哨兵（E-0050）。
pub const NEXT_COUNT: usize = 2712;
/// D 表项数（E-0050）。
pub const CHECK_COUNT: usize = 2712;
/// E 表项数（E-0050）。
pub const DEFAULT_COUNT: usize = 1780;
/// F 表项数（E-0050）。
pub const ROWBASE_COUNT: usize = 1779;

/// 失败态（default 链终点 0x6f2=1778；E-0086/E-0050）。
pub const FAIL_STATE: u32 = 0x6F2;
/// 装包界（next/check 2712 = 0xa97+1；`idx < 0xa97` 才查 check；E-0086/E-0050）。
pub const PACK_BOUND: u32 = 0xA97;
/// 描述符类 id 掩码（低 9 位；E-0086）。
pub const CLASS_MASK: u32 = 0x1FF;

/// token 阶梯 7 个非线性交换点（E-0086 事实①：三组交换 0x8b↔0x8c、0xdf↔0xe0、
/// 0xf9/0xfa/0xfb 3-轮换；`{类, token}`）。
pub const LADDER_SWAP_POINTS: [(u32, u32); 7] = [
    (0x8B, 0x16B),
    (0x8C, 0x16A),
    (0xDF, 0x1BF),
    (0xE0, 0x1BE),
    (0xF9, 0x1DA),
    (0xFA, 0x1D8),
    (0xFB, 0x1D9),
];

/// 词法类 id（E-0086 事实⑤特判族；语料计数见登记摘要）。
pub mod classes {
    /// 空白/换行串（default 分支：span 消费后重扫，**无 token**）。
    pub const WHITESPACE: u32 = 0;
    /// `//` 行注释（default 分支：同上，**无 token**）。
    pub const LINE_COMMENT: u32 = 1;
    /// UTF-8 BOM（EF BB BF，3 档文件头；default 分支，**无 token**）。
    pub const BOM: u32 = 2;
    /// `/*` 块注释 opener（无 token；跳段体未复刻）。
    pub const BLOCK_COMMENT: u32 = 3;
    /// 串字面（token 0x102）。
    pub const STRING: u32 = 4;
    /// 带符号十进制（`Ordinal_575`→token 0x100，值落语句对象 +0x24）。
    pub const INT_DEC: u32 = 5;
    /// 十六进制（strtol 基 16→token 0x100）。
    pub const INT_HEX: u32 = 6;
    /// 八进制形（strtol 基 8→token 0x100）。
    pub const INT_OCT: u32 = 7;
    /// 浮点（`Ordinal_574`→token 0x101）。
    pub const FLOAT: u32 = 8;
    /// 标识符/路径类（token 0x1ea，语料最大类）。
    pub const IDENT: u32 = 0x10B;
}

/// 表装载错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DfaError {
    /// 表 RVA 不在文件后备区（E-0050：七表应全在 `.data` 文件后备段）。
    RvaUnavailable(u32),
    /// 读回字节数与登记表长不符。
    TableLen { rva: u32, want: usize, got: usize },
}

/// 双数组 trie 词法器（七表转录，语义见模块文档）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dfa {
    token_desc: Vec<u32>,
    accept: Vec<u32>,
    next: Vec<u32>,
    check: Vec<u32>,
    default: Vec<u32>,
    rowbase: Vec<u32>,
    accept_mask: [u8; 8],
}

fn read_u32_table(pe: &PeImage, rva: u32, count: usize) -> Result<Vec<u32>, DfaError> {
    let bytes = pe
        .read(rva, count * 4)
        .ok_or(DfaError::RvaUnavailable(rva))?;
    if bytes.len() != count * 4 {
        return Err(DfaError::TableLen {
            rva,
            want: count * 4,
            got: bytes.len(),
        });
    }
    Ok(bytes
        .chunks_exact(4)
        .map(|c| u32::from_le_bytes(c.try_into().expect("chunks_exact(4) 逐段 4 字节")))
        .collect())
}

impl Dfa {
    /// 从冻结 Game.dll 的 PE 映像装载七表（表长按 E-0050 登记值固定）。
    pub fn from_pe(pe: &PeImage) -> Result<Dfa, DfaError> {
        let mut mask = [0u8; 8];
        let mask_bytes = pe
            .read(TABLE_ACCEPT_MASK_RVA, 8)
            .ok_or(DfaError::RvaUnavailable(TABLE_ACCEPT_MASK_RVA))?;
        mask.copy_from_slice(mask_bytes);
        Ok(Dfa {
            token_desc: read_u32_table(pe, TABLE_TOKEN_DESC_RVA, TOKEN_DESC_COUNT)?,
            accept: read_u32_table(pe, TABLE_ACCEPT_RVA, ACCEPT_COUNT)?,
            next: read_u32_table(pe, TABLE_NEXT_RVA, NEXT_COUNT)?,
            check: read_u32_table(pe, TABLE_CHECK_RVA, CHECK_COUNT)?,
            default: read_u32_table(pe, TABLE_DEFAULT_RVA, DEFAULT_COUNT)?,
            rowbase: read_u32_table(pe, TABLE_ROWBASE_RVA, ROWBASE_COUNT)?,
            accept_mask: mask,
        })
    }

    /// A 表切片（token 描述池）。
    pub fn token_desc(&self) -> &[u32] {
        &self.token_desc
    }
    /// B 表切片（接受区间对）。
    pub fn accept(&self) -> &[u32] {
        &self.accept
    }
    /// C 表切片（DFA next）。
    pub fn next(&self) -> &[u32] {
        &self.next
    }
    /// D 表切片（DFA check）。
    pub fn check(&self) -> &[u32] {
        &self.check
    }
    /// E 表切片（default 失败链）。
    pub fn default(&self) -> &[u32] {
        &self.default
    }
    /// F 表切片（行基址）。
    pub fn rowbase(&self) -> &[u32] {
        &self.rowbase
    }
    /// G 表掩码（本档表集为死代码面，仅物理转录；E-0086 事实④）。
    pub fn accept_mask(&self) -> &[u8; 8] {
        &self.accept_mask
    }

    /// 单步转移（伪码 70-76 行转录）：`idx = F[s]+ch`，合法 iff
    /// `idx < PACK_BOUND && D[idx] == s` → `C[idx]`；否则 `s = E[s]` 重试，
    /// 至 [`FAIL_STATE`] 终止返回 `None`。迭代限界 16 与登记重构同口径
    /// （default 链防御限界；语料全通过证明实链远短于此）。
    pub fn step(&self, mut state: u32, ch: u8) -> Option<u32> {
        for _ in 0..16 {
            let idx = self.rowbase[state as usize].wrapping_add(ch as u32);
            if idx < PACK_BOUND && self.check[idx as usize] == state {
                return Some(self.next[idx as usize]);
            }
            if state == FAIL_STATE {
                return None;
            }
            state = self.default[state as usize];
        }
        None
    }

    /// 最长匹配 + 回扫最近接受态（运行时位图走查的行为重构，E-0086 事实④：
    /// 本档表集位图走查为死代码，「回扫最近接受态」即唯一执行路径）。
    ///
    /// 返回 `len` = 消费字节数（≥1）、`state` = 接受态、`desc` = 描述符
    /// `A[B[接受态]]`（低 9 位 = 类 id，见 [`matched_class`]）。起点恒根态 0
    /// （起点表第二槽未证，154 关键字 + 66 档全消费反证支持）。
    pub fn walk(&self, text: &[u8]) -> Option<DfaMatch> {
        let mut states = Vec::with_capacity(text.len() + 1);
        let mut s = 0u32;
        states.push(s);
        for &ch in text {
            match self.step(s, ch) {
                Some(ns) => {
                    states.push(ns);
                    s = ns;
                }
                None => break,
            }
        }
        for j in (1..states.len()).rev() {
            let st = states[j] as usize;
            if self.accept[st] < self.accept[st + 1] {
                let desc = self.token_desc[self.accept[st] as usize];
                return Some(DfaMatch {
                    len: j,
                    state: states[j],
                    desc,
                });
            }
        }
        None
    }

    /// 全文走查（登记重构 `lex()` 同口径）：起点恒 0；类 3 span 消费不出
    /// token（跳段未复刻）；死点 = 跳 1 字节并记录位置。
    ///
    /// 返回：`spans` = 全部类 span（含类 3，供死点归因/噪声核查）；
    /// `tokens` = 非类 3 的 span（**E-0086/E-0091 计数口径**，含类 0/1/2 span
    /// 以对齐登记锚 73972——它们 [`DfaSpan::token`] 返 `None`，原版词法器不出
    /// token）；`dead` = 死点字节位置（原版未知字符回调路径，语义未证）。
    pub fn tokenize(&self, data: &[u8]) -> DfaLex {
        let mut spans = Vec::new();
        let mut tokens = Vec::new();
        let mut dead = Vec::new();
        let mut pos = 0usize;
        while pos < data.len() {
            match self.walk(&data[pos..]) {
                None => {
                    dead.push(pos);
                    pos += 1;
                }
                Some(m) => {
                    let span = DfaSpan {
                        class: m.desc & CLASS_MASK,
                        start: pos,
                        len: m.len,
                    };
                    if span.class != classes::BLOCK_COMMENT {
                        tokens.push(span);
                    }
                    spans.push(span);
                    pos += m.len;
                }
            }
        }
        DfaLex {
            spans,
            tokens,
            dead,
        }
    }
}

/// 一次 DFA 接受（[`Dfa::walk`] 出参）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DfaMatch {
    /// 消费字节数（≥1；回扫下限 1 与登记重构同口径）。
    pub len: usize,
    /// 接受态。
    pub state: u32,
    /// 描述符 `A[B[state]]`；低 9 位 = 类 id（[`CLASS_MASK`]）。
    pub desc: u32,
}

impl DfaMatch {
    /// 类 id（`desc & 0x1ff`）。
    pub fn matched_class(&self) -> u32 {
        self.desc & CLASS_MASK
    }
}

/// 一个类 span（[`Dfa::tokenize`] 出参元素）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DfaSpan {
    /// 类 id（描述符低 9 位）。
    pub class: u32,
    /// 源字节起点。
    pub start: usize,
    /// 源字节数。
    pub len: usize,
}

impl DfaSpan {
    /// span 文本（字节切片）。
    pub fn text<'d>(&self, data: &'d [u8]) -> &'d [u8] {
        &data[self.start..self.start + self.len]
    }

    /// 词法 token（E-0086 阶梯特判族：单字符类 token = 字节自身，故需首字节）。
    /// 类 0/1/2/3 与阶梯外类返 `None`（前四类原版不出 token，见
    /// [`token_of_class`]）。
    pub fn token(&self, data: &[u8]) -> Option<u32> {
        token_of_class(self.class, data[self.start])
    }
}

/// [`Dfa::tokenize`] 出参。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DfaLex {
    /// 全部类 span（含类 3 注释 opener）。
    pub spans: Vec<DfaSpan>,
    /// 非类 3 的 span（E-0086/E-0091 计数口径；类 0/1/2 span 在列但
    /// [`DfaSpan::token`] 返 `None`——原版 default 分支不出 token）。
    pub tokens: Vec<DfaSpan>,
    /// 死点字节位置（未知字符回调路径，按跳 1 字节重构）。
    pub dead: Vec<usize>,
}

/// 类 id → 词法 token（E-0086 阶梯 + 特判族转录）。
///
/// `first_byte` 仅被单字符类（0x1d..0x37，token = 字节自身）消费。
/// 返回 `None`：类 3（注释 opener 无 token）、**类 0/1/2（空白/行注释/BOM——
/// 伪码 `default:` 分支消费 span 后 `goto LAB_6f06d6f7` 重扫，不返回 token；
/// E-0014 伪码在库、E-0187 对账定案）**、以及阶梯外类（0xa..=0x12 等未在伪码
/// switch 的类）。
///
/// **0x100/0x101 是字面量类型 token**（整型/浮点），不是空白/注释标记：E-0085
/// `FUN_6f07f8b0` ReadFloat 按 `0x101` 直采浮点、`0x100` 整数转 float，E-0100
/// `FUN_6f07f910` RD_RAW 仅接受 `0x100`——按编号丢弃它们会丢掉全部数字字面量。
pub fn token_of_class(class: u32, first_byte: u8) -> Option<u32> {
    match class {
        classes::BLOCK_COMMENT => None,
        classes::STRING => Some(0x102),
        classes::INT_DEC | classes::INT_HEX | classes::INT_OCT => Some(0x100),
        classes::FLOAT => Some(0x101),
        classes::WHITESPACE | classes::LINE_COMMENT | classes::BOM => None,
        0x1D..=0x37 => Some(first_byte as u32),
        9..=0x1C => Some(0x103 + (class - 9)),
        0x38..=0x10B => {
            let linear = 0x117 + (class - 0x38);
            Some(
                LADDER_SWAP_POINTS
                    .iter()
                    .find(|&(c, _)| *c == class)
                    .map_or(linear, |&(_, t)| t),
            )
        }
        _ => None,
    }
}
