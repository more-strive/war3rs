//! 输入链门禁面（E-0146 产品化）：字符类别验证器 + TAB 方向推进 + 三态 hwnd 取值器。
//!
//! 证据链：E-0146（事实①分发器落穿/③TAB 方向遍历/④三态取值器+149750 勘误）、
//! E-0072（事实①勘误定案=FUN_6f152070 字符类别验证器与掩码位）、E-0087
//! （分发器 WM_CHAR 段/哔声吞掉/IsDialogMessageA 公共尾）、E-0068（修饰键探针/
//! hwnd 解析器线性扫）、E-0101（帧族槽 22/23=焦点索引设/取语义锚）。
//!
//! 本模块只落**纯决策面**（可无头断言的语义算法）；接线面不实现：分发器/
//! 解析器/注册窗口数组（pump.rs/observer.rs 主场，本刀不碰）、掩码字段写侧
//! （E-0146 未决①）、type 0xf 类名（未决②）、0x110f 接收方（未决④）。

/// 消费链 FUN/常量锚（活档互证面；语义出处见各条注记）。
pub mod anchor {
    /// UI 键盘路由分发器（E-0087 事实①；WM_CHAR 验证 0→哔声吞掉/1→落穿公共尾）。
    pub const UI_DISPATCHER: u32 = 0x6f14_e350;
    /// hwnd 解析器=注册窗口数组线性扫（this+0x18 计数/+0x1c 数组/vt+0x4c 虚探；
    /// E-0068 事实①+E-0146 事实④全文复核）。
    pub const HWND_RESOLVER: u32 = 0x6f14_9710;
    /// 字符类别验证器（E-0072 勘误定案：非插入器；41 指令）。
    pub const CHAR_VALIDATOR: u32 = 0x6f15_2070;
    /// type-4 门（+0x34==0 静默放行；E-0146 事实①复核）。
    pub const TYPE4_GATE: u32 = 0x6f14_af70;
    /// type-0xa 门（使能门+0x84 门；E-0146 事实①复核）。
    pub const TYPEA_GATE: u32 = 0x6f14_afa0;
    /// type-0xa 使能探针=SendMessageA(this+0x14, 0x110f, 0, 0)（E-0072 事实④）。
    pub const TYPEA_ENABLE_PROBE: u32 = 0x6f14_9a20;
    /// 引擎自定义使能消息（全库唯一真引用=TYPEA_ENABLE_PROBE 体内；接收方不在
    /// 引擎 wndproc 常量分派面，E-0146 事实②）。
    pub const ENABLE_MSG: u32 = 0x110f;
    /// 验证拒绝哔声（MessageBeep(0)；分发器返 1 吞掉）。
    pub const BEEP_DENY: u32 = 0x6f14_d370;
    /// 修饰键三态探针（sel 0/1/2→Ctrl/Shift/Alt，GetKeyState&0xf000；E-0068 事实④）。
    pub const MODIFIER_PROBE: u32 = 0x6f14_d8b0;
    /// TAB 方向遍历（type 0xf 对象扫描+方向推进+槽22 设/槽23 取；E-0146 事实③）。
    pub const TAB_DIRECTION: u32 = 0x6f14_bca0;
    /// TAB 焦点链（+0x60 门/注册表线性序遍历；E-0072 事实②）。
    pub const TAB_CYCLE: u32 = 0x6f14_d190;
    /// 焦点查询门=(this+0x4)==FUN_6f14d670(2)（E-0072 事实③/E-0146 事实④）。
    pub const FOCUS_QUERY: u32 = 0x6f14_b050;
    /// 当前对象解析=GetFocus()→HWND_RESOLVER（E-0146 事实④；勘误：+0x30 不在本体）。
    pub const FOCUS_RESOLVER: u32 = 0x6f14_9750;
    /// 三态 hwnd 取值器（E-0146 事实④）。
    pub const HWND_SOURCE: u32 = 0x6f14_d670;
    /// 三态取值器 sel0 全局 hwnd（E-0146 事实④）。
    pub const GLOBAL_HWND: u32 = 0x6fb_da9cc;
    /// ESC 处理器（二段定名 FUN_6f14c5f0；E-0146 事实④）。
    pub const ESC_HANDLER: u32 = 0x6f14_b7c0;
    /// TAB 遍历计数上限取值器（E-0146 事实③）。
    pub const INDEX_COUNT: u32 = 0x6f14_9fe0;
}

/// 字符类别验证器掩码位（E-0072 勘误定案：type-4 +0x38 / type-0xa +0x88 字段值；
/// 位值序列 0x01/0x02/0x04/0x08/0x10/0x20/0x40 二进制递进）。
pub mod char_class {
    /// 字母 a-z / A-Z（bit1）。
    pub const LETTERS: u32 = 0x01;
    /// 数字 0-9（bit2）。
    pub const DIGITS: u32 = 0x02;
    /// 符号 '+' (0x2b) / '-' (0x2d)（bit4）。
    pub const SIGN: u32 = 0x04;
    /// 句点 '.' (0x2e)（bit8）。
    pub const DOT: u32 = 0x08;
    /// 空格 (0x20)（bit0x10）。
    pub const SPACE: u32 = 0x10;
    /// 下划线 '_' (0x5f)（bit0x20）。
    pub const UNDERSCORE: u32 = 0x20;
    /// 高位字符（>= 0x7f）（bit0x40）。
    pub const HIGH: u32 = 0x40;
}

/// 字符类别验证器（FUN_6f152070 转录，E-0072 勘误定案 + E-0146 事实①复核）：
///
/// - `ch < 0x20`（控制字符）**静默放行**——不经掩码判定；
/// - 否则命中 `mask` 允许类任一位即放行；全不中拒（分发器对拒绝触发哔声并吞掉）。
pub fn char_allowed(mask: u32, ch: u8) -> bool {
    if ch < 0x20 {
        return true;
    }
    let ok_letter = mask & char_class::LETTERS != 0 && ch.is_ascii_alphabetic();
    let ok_digit = mask & char_class::DIGITS != 0 && ch.is_ascii_digit();
    let ok_sign = mask & char_class::SIGN != 0 && (ch == b'+' || ch == b'-');
    let ok_dot = mask & char_class::DOT != 0 && ch == b'.';
    let ok_space = mask & char_class::SPACE != 0 && ch == b' ';
    let ok_underscore = mask & char_class::UNDERSCORE != 0 && ch == b'_';
    let ok_high = mask & char_class::HIGH != 0 && ch >= 0x7f;
    ok_letter || ok_digit || ok_sign || ok_dot || ok_space || ok_underscore || ok_high
}

/// TAB 方向推进算法（FUN_6f14bca0 算法面转录，E-0146 事实③）：
///
/// - 非修饰（`backward=false`）→ `current+1`；修饰（Ctrl）→ `current-1`；
/// - 负值回绕到 `count-1`（末位）；`>= count` 回绕到 `0`（首位）。
///
/// `current` 语义=槽 23（焦点索引取）当前值；结果喂槽 22（焦点索引设）。
/// 调用方保证 `0 <= current < count`（原版无入参守卫，越界输入不定义）。
pub fn tab_next_index(current: i32, count: i32, backward: bool) -> i32 {
    let mut next = if backward { current - 1 } else { current + 1 };
    if next < 0 {
        next = count - 1;
    }
    if count <= next {
        next = 0;
    }
    next
}

/// 三态 hwnd 取值器选择（FUN_6f14d670，E-0146 事实④）。
///
/// sel 值即原版 switch 分支：0=引擎全局 hwnd（[DAT_6fbda9cc]）、1=GetActiveWindow、
/// 2=GetForegroundWindow。焦点查询门（FUN_6f14b050）与 sel=2 比较。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HwndSource {
    /// sel 0：引擎全局 hwnd。
    Global,
    /// sel 1：GetActiveWindow()。
    Active,
    /// sel 2：GetForegroundWindow()——焦点查询门比较目标。
    Foreground,
}

impl HwndSource {
    /// 原版 sel 值。
    pub fn selector(&self) -> u32 {
        match self {
            HwndSource::Global => 0,
            HwndSource::Active => 1,
            HwndSource::Foreground => 2,
        }
    }
}

/// 焦点查询门（FUN_6f14b050 语义）：`this+0x4 == FUN_6f14d670(2)`——
/// 判定本对象是否持有前台焦点（E-0072 事实③ + E-0146 事实④ sel2=Foreground 定案）。
pub fn focus_gate_matches(current_hwnd_field: u32, foreground: u32) -> bool {
    current_hwnd_field == foreground
}
