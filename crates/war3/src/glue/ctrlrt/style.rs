//! ControlStyle 名表→def 旗标字→域B 装配位全链（E-0325 增补十二事实㊿ 定谳；
//! MENU-FOCUS8-W R196 消费刀，2026-12-11；纯消费零 REA job）。
//!
//! # 证据契约
//!
//! 权威面＝`docs/evidence/e0325.md` 增补十二事实㊿＋`evidence/summaries/
//! e0325n-focusxref-ev.txt` §F（全摘要 **66 PASS / 0 FAIL / 0 SKIP**，11,478 B，
//! sha256 `153756fe…0786b`）；模型来源＝`evidence/parsers/
//! probe_e0325n_focusxref_ev.py`（零桥 capstone＋byte-scan；Storm.dll 只读静态）。
//! 前序在库锚（查库命中即引）：E-0255 增补E「`0x146 ControlStyle`→
//! `FUN_6f0804b0` 名表解析→def+0x18c」＋名表 VA `0x6f959b28`／E-0169 fact④「域B
//! bit9/bit10＝装配链位（`FUN_6f093e40` 按 +0x18c 的 0x200/0x400 条件置/清）」／
//! E-0111 事实③（FontFlags 读名器共用分隔串 `0x6f956d8c`）。
//!
//! 闭环定谳（事实㊿）：FDF `ControlStyle` 名单 →解析向→ def 旗标字 `+0x18c`
//! →装配步→ 域B（`+0x1cc`）bit9/bit10 置/清 → CButtonFrame 槽66 外态（增补十一
//! 事实㊷：按下∧~bit9→`0x67` Down／其余→`0x66` Up）⇒ **域B bit9＝按钮类域的
//! ControlStyle AUTODOWN**（类位3）。
//!
//! - **名表** [`CONTROL_STYLE_TABLE`]（`0x6f959b28`，11 项×0xC
//!   `{名串指针, 旗标位, 类位号}`，F1 全钉；表序＝本表序）。
//! - **解析向** [`PARSE_HANDLER_VA`] `FUN_6f0804b0`（ret 4）＝Storm!#504 token
//!   拷贝（分隔集 [`PARSE_DELIMITERS`]）循环→Storm!#508 逐名比对→命中 OR
//!   旗标位→11 项走查（`esi<0x84`）＝[`parse_control_style`]；E8 caller 恰 3
//!   ＝两克隆 [`PARSE_CLONES`]（163B 编译器克隆，零 caller＝表派发）＋
//!   `0x6f080c55`∈`FUN_6f080c30`（attr 派发宿主）。
//! - **序列化向** [`SERIALIZER_VA`] `FUN_6f080600`（ret 8）＝`(ecx=flags,
//!   edx=kind, buf, cap)`：`flags∧entry.旗标位`→`kind∧(1<<entry.类位号)` 双门
//!   （**类位号＝移位量，非位掩码**）→Storm!#503 以 [`SERIALIZE_JOINER`] 串接
//!   ＝[`serialize_control_style`]；唯一消费链 `0x6f080dfe`∈`FUN_6f080dd0`←
//!   `0x6f08025b`∈`FUN_6f080250`。
//! - **装配步** [`TRANSFER_HANDLER_VA`] `FUN_6f093e40`（ret 0xc；E-0169 fact④
//!   写方体坐实）＝`ecx` 宿主（`+0x18c` 旗标／`+0x194` 名数组／`+0x19c` 计数）、
//!   `edx` 域B 承载：`test [+0x18c],0x200`→置 `FUN_6f0be300`／清 `FUN_6f0bf320`
//!   （`ecx=edi`）；`0x400` 同形＝[`transfer_style_bits`]（走
//!   [`super::DomainState::set_b`]／[`super::DomainState::clear_b`] 单源）；唯一
//!   引用＝分发表 [`TRANSFER_DISPATCH_TABLE_VA`] 槽 [`TRANSFER_DISPATCH_SLOT`]
//!   （零 E8/E9）。子件遍历（`FUN_6f0516f0`→`FUN_6f09ef40` intern→
//!   `FUN_6f0b16b0`）＝调用形状登记，被调体未取证不转录。
//! - `FUN_6f095170`（[`BIT10_WRAPPER_VA`]）＝bit10 包装（arg 非 0→`0x400` 置／
//!   否则清，尾跳）＝**零引用未接线体**（F10）——登记不造。
//!
//! # 与产品现行承载的关系
//!
//! 位常量单源＝[`super::domain_b::ASSEMBLY_BIT9`]／[`super::domain_b::
//! ASSEMBLY_BIT10`]（旧名「装配链位」＝写方体口径；本刀补类域名——bit9 在按钮
//! 类域＝AUTODOWN、复选域＝EXCLUSIVE、列表域＝SHIFTDESELECT，bit10＝ATLEASTONE；
//! 位义随 `(1<<类位号)∧kind` 按帧类域分流，故位常量保持类中性名不改）；
//! def 旗标字偏移＝[`super::targets::OFF_FDF_FLAG_WORD`]。全链落到
//! `menuflow::tabnav::button_state_index` 入口为止
//! （[`crate::menuflow::tabnav::button_state_from_style`]）——按钮四态纹理
//! 索引通道仍未建（增补十一沿留3 未闭）；控件装配站零接线＝语料全域
//! ControlStyle 零 AUTODOWN/ATLEASTONE 声明 ⇒ 装配步对语料恒清位，与
//! `Control::new` 零初值等价（`menu_focus8_e0325` 语料普查钉死）。
//!
//! # 显式未决/UNPROVEN 边界
//!
//! - Storm!#504 逐字节体未取证（`loadsrc` 同口径）：按「分隔字符集切分、跳
//!   连续分隔」建模；≥`0x80` 字节 token 的截断/续读行为＝UNPROVEN（名集最长
//!   20 字节，不影响旗标结果域）。
//! - Storm!#508 按 `strcmp` 记法转录为逐字节相等；大小写不敏感读法无证据，
//!   不做归一化。
//! - 序列化向零命中时的出参形（是否清 `buf`）摘要未钉＝UNPROVEN；本核自空串
//!   累加返回空串。`kind` 掩码参业务名（`FUN_6f080600` arg2）与
//!   `FUN_6f080dd0`／`FUN_6f080250` 上下游＝增补十二沿留5。

use super::{domain_b, DomainState};

// ─────────────────────────
// 活档锚常量（E-0325 增补十二事实㊿）
// ─────────────────────────

/// ControlStyle 名表 VA（11 项×0xC；E-0255 增补E 同锚）。
pub const CONTROL_STYLE_TABLE_VA: u32 = 0x6f95_9b28;
/// 解析向 `FUN_6f0804b0`（ret 4；attr `0x146` 处理器，F3 全体钉）。
pub const PARSE_HANDLER_VA: u32 = 0x6f08_04b0;
/// 解析向两克隆体（各 163B，差异恰 10 字节＝四处 call rel32 尾字节；F4）。
pub const PARSE_CLONES: [u32; 2] = [0x6f08_0400, 0x6f08_0550];
/// 解析向第三 caller 宿主 `FUN_6f080c30`（attr 派发宿主，站 `0x6f080c55`；F5）。
pub const ATTR_DISPATCH_HOST_VA: u32 = 0x6f08_0c30;
/// 解析分隔集 `" |"`（Storm!#504 第四参；F2）。
pub const PARSE_DELIMITERS: &str = " |";
/// 解析分隔集 VA（== `crate::font::FONTFLAGS_DELIM_VA`，E-0111 事实③ 同串）。
pub const PARSE_DELIMITERS_VA: u32 = 0x6f956_d8c;
/// 解析 token 缓冲容量（Storm!#504 第三参 `push 0x80`；F3）。
pub const PARSE_TOKEN_CAP: usize = 0x80;
/// 序列化向 `FUN_6f080600`（ret 8；F6 全体钉）。
pub const SERIALIZER_VA: u32 = 0x6f08_0600;
/// 序列化连接符 `"|"`（Storm!#503 串接；F2/F6）。
pub const SERIALIZE_JOINER: &str = "|";
/// 序列化连接符 VA。
pub const SERIALIZE_JOINER_VA: u32 = 0x6f956_d90;
/// 装配步 `FUN_6f093e40`（ret 0xc；F8 全体钉；E-0169 fact④ 写方体）。
pub const TRANSFER_HANDLER_VA: u32 = 0x6f09_3e40;
/// apply 型处理器派发表 `PTR_LAB 0x6f95a4a0`（EV10 事实㉟ 同表；F9）。
pub const TRANSFER_DISPATCH_TABLE_VA: u32 = 0x6f95_a4a0;
/// 装配步在派发表中的槽位（唯一引用 `表+0x38`＝零 E8/E9；F9）。
pub const TRANSFER_DISPATCH_SLOT: usize = 14;
/// bit10 包装 `FUN_6f095170`（零引用未接线体；F10）。
pub const BIT10_WRAPPER_VA: u32 = 0x6f09_5170;
/// 宿主名数组偏移 `+0x194`（子件遍历名表；F8）。
pub const OFF_STYLE_NAME_ARRAY: usize = 0x194;
/// 宿主名计数偏移 `+0x19c`（子件遍历界；F8）。
pub const OFF_STYLE_COUNT: usize = 0x19c;

/// ControlStyle 名表一行 `{名, 旗标位, 类位号}`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ControlStyleRow {
    /// 名串（Storm!#508 逐名比对键）。
    pub name: &'static str,
    /// 旗标位（解析向命中 OR 入 def 旗标字；装配步按 `0x200`/`0x400` 原值
    /// 测试）。
    pub flag: u32,
    /// 类位号（序列化向移位量：`kind & (1 << 类位号)`）。
    pub class_pos: u32,
}

/// ControlStyle 名表（`0x6f959b28`，11 项×0xC；F1 字节钉，表序＝本表序）。
/// 类位号 2＝CONTROL 基类域六名／3＝按钮域 AUTODOWN／14＝复选域
/// EXCLUSIVE·ATLEASTONE／15＝列表域 HIGHLIGHT·SHIFTDESELECT；同位异名
/// （`0x200`：AUTODOWN／SHIFTDESELECT／EXCLUSIVE）由序列化向按 kind 分流。
pub const CONTROL_STYLE_TABLE: [ControlStyleRow; 11] = [
    ControlStyleRow {
        name: "AUTODOWN",
        flag: 0x200,
        class_pos: 3,
    },
    ControlStyleRow {
        name: "AUTOTRACK",
        flag: 0x1,
        class_pos: 2,
    },
    ControlStyleRow {
        name: "CLICKONMOUSEDOWN",
        flag: 0x2,
        class_pos: 2,
    },
    ControlStyleRow {
        name: "RELEASENOTIFY",
        flag: 0x4,
        class_pos: 2,
    },
    ControlStyleRow {
        name: "DRAG",
        flag: 0x8,
        class_pos: 2,
    },
    ControlStyleRow {
        name: "HIGHLIGHTONFOCUS",
        flag: 0x10,
        class_pos: 2,
    },
    ControlStyleRow {
        name: "HIGHLIGHTONMOUSEOVER",
        flag: 0x40,
        class_pos: 2,
    },
    ControlStyleRow {
        name: "HIGHLIGHT",
        flag: 0x100,
        class_pos: 15,
    },
    ControlStyleRow {
        name: "SHIFTDESELECT",
        flag: 0x200,
        class_pos: 15,
    },
    ControlStyleRow {
        name: "EXCLUSIVE",
        flag: 0x200,
        class_pos: 14,
    },
    ControlStyleRow {
        name: "ATLEASTONE",
        flag: 0x400,
        class_pos: 14,
    },
];

/// 装配步置/清结果 `(bit9 值变化, bit10 值变化)`——＝`DomainState::set_b`／
/// `clear_b` 的「值变化」位（原版两原语变则尾跳 vt[61]）。
pub type StyleTransfer = (bool, bool);

/// 名表查行（Storm!#508 逐名比对：逐字节相等，未知名＝`None`）。
pub fn control_style_row(name: &str) -> Option<&'static ControlStyleRow> {
    CONTROL_STYLE_TABLE.iter().find(|row| row.name == name)
}

/// 解析向纯核（`FUN_6f0804b0` ret 4 机械转录）：`ControlStyle` 声明串 → def
/// 旗标字。Storm!#504 按分隔集 [`PARSE_DELIMITERS`] 切 token（连续分隔/首尾
/// 分隔＝空 token 忽略），逐 token 走查名表，命中 OR 旗标位；**未知名贡献 0**
/// （11 项走查无 `or` 即直过）。
pub fn parse_control_style(text: &str) -> u32 {
    let mut flags = 0;
    for token in text.split(|c: char| PARSE_DELIMITERS.contains(c)) {
        if token.is_empty() {
            continue;
        }
        if let Some(row) = control_style_row(token) {
            flags |= row.flag;
        }
    }
    flags
}

/// 序列化向纯核（`FUN_6f080600` ret 8 机械转录）：`(flags, kind)` → 名单串。
/// 逐名表行（表序）：`flags & 行.旗标位 != 0` ∧ `kind & (1 << 行.类位号) != 0`
/// 双门命中才追加，多项间以 [`SERIALIZE_JOINER`] 连接（首项前不加连接符）。
/// `kind` 的位＝类位号移位量（类位 14/15 名须 `kind` 的 bit14/15）。
pub fn serialize_control_style(flags: u32, kind: u32) -> String {
    let mut out = String::new();
    for row in CONTROL_STYLE_TABLE.iter() {
        if flags & row.flag == 0 || kind & (1u32 << row.class_pos) == 0 {
            continue;
        }
        if !out.is_empty() {
            out.push_str(SERIALIZE_JOINER);
        }
        out.push_str(row.name);
    }
    out
}

/// 装配步纯核（`FUN_6f093e40` 自身位段机械转录）：宿主 def 旗标字 → 域B
/// 承载的 bit9/bit10 **置或清**（权威写，非只置）。
///
/// - `style_flags & 0x200 != 0` → [`DomainState::set_b`]（`FUN_6f0be300`），
///   否则 [`DomainState::clear_b`]（`FUN_6f0bf320`）——位
///   [`domain_b::ASSEMBLY_BIT9`]；
/// - `0x400` 同形——位 [`domain_b::ASSEMBLY_BIT10`]。
///
/// 清位走粘滞域并入式（`(~p & cur) | sticky`）：粘滞位不可被本步摘除。
/// 宿主子件遍历段（名数组 `+0x194`／计数 `+0x19c` → `FUN_6f0b16b0`）被调体
/// 未取证，不在本核。
pub fn transfer_style_bits(style_flags: u32, target: &mut DomainState) -> StyleTransfer {
    let bit9 = if style_flags & domain_b::ASSEMBLY_BIT9 != 0 {
        target.set_b(domain_b::ASSEMBLY_BIT9)
    } else {
        target.clear_b(domain_b::ASSEMBLY_BIT9)
    };
    let bit10 = if style_flags & domain_b::ASSEMBLY_BIT10 != 0 {
        target.set_b(domain_b::ASSEMBLY_BIT10)
    } else {
        target.clear_b(domain_b::ASSEMBLY_BIT10)
    };
    (bit9, bit10)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn style_table_is_eleven_unique_names_in_table_order() {
        // F1：11 项；名唯一；类位号域 {2, 3, 14, 15}；旗标位域含同位异名。
        assert_eq!(CONTROL_STYLE_TABLE.len(), 11);
        let mut names: Vec<&str> = CONTROL_STYLE_TABLE.iter().map(|r| r.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 11, "名集唯一");
        assert_eq!(CONTROL_STYLE_TABLE[0].name, "AUTODOWN", "首名锚（E-0255）");
        let same_bit: Vec<&str> = CONTROL_STYLE_TABLE
            .iter()
            .filter(|r| r.flag == 0x200)
            .map(|r| r.name)
            .collect();
        assert_eq!(
            same_bit,
            ["AUTODOWN", "SHIFTDESELECT", "EXCLUSIVE"],
            "同位异名三名"
        );
    }

    #[test]
    fn parse_ors_bits_and_ignores_unknown() {
        assert_eq!(parse_control_style(""), 0);
        assert_eq!(parse_control_style("AUTOTRACK|HIGHLIGHTONMOUSEOVER"), 0x41);
        assert_eq!(parse_control_style(" | AUTODOWN | HIGHLIGHT | "), 0x300);
        assert_eq!(
            parse_control_style("AUTODOWN|SHIFTDESELECT|EXCLUSIVE"),
            0x200
        );
        assert_eq!(
            parse_control_style("AUTOTRACK|BOGUS|DRAG"),
            0x9,
            "未知名贡献 0"
        );
        assert_eq!(
            control_style_row("BOGUS"),
            None,
            "未知名无命中（大小写变体行为＝UNPROVEN 边界，不钉）"
        );
    }

    #[test]
    fn serialize_double_gate_table_order() {
        assert_eq!(
            serialize_control_style(0x41, 1 << 2),
            "AUTOTRACK|HIGHLIGHTONMOUSEOVER"
        );
        assert_eq!(serialize_control_style(0x200, 1 << 3), "AUTODOWN");
        assert_eq!(serialize_control_style(0x200, 1 << 15), "SHIFTDESELECT");
        assert_eq!(serialize_control_style(0x200, 1 << 14), "EXCLUSIVE");
        assert_eq!(serialize_control_style(0x200, 0), "");
        assert_eq!(
            serialize_control_style(0x600, 1 << 14),
            "EXCLUSIVE|ATLEASTONE"
        );
    }

    #[test]
    fn transfer_is_authoritative_set_or_clear() {
        let mut st = DomainState::default();
        assert_eq!(transfer_style_bits(0x200, &mut st), (true, false));
        assert_eq!(st.b_cur, 0x200);
        assert_eq!(
            transfer_style_bits(0, &mut st),
            (true, false),
            "无 AUTODOWN 即清位"
        );
        assert_eq!(st.b_cur, 0);
        assert_eq!(transfer_style_bits(0x400, &mut st), (false, true));
        assert_eq!(st.b_cur, 0x400);
        assert_eq!(
            transfer_style_bits(0x400, &mut st),
            (false, false),
            "已置＝零变化"
        );
    }
}
