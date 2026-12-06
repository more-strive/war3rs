//! fdf::fields —— FDF 值语义**写侧**产品化：值→帧对象字段应用面
//! （E-0085 事实④ + E-0100 事实②）。
//!
//! 值语义三刀的分层：
//! - [`super::value`]（E-0097）：值文法层——值文本→类型化值（颜色四元组
//!   [`ColorValue`]/SetPoint 节点/锚点槽位/枚举映射）；
//! - 本模块（E-0085 事实④ / E-0100 事实②）：写侧——类型化值→帧对象（IFD）字段的
//!   契约常量与纯模型：三套位掩码 setter 面 + 其余小对象旗标面
//!   （[`MASK_FACES`]/[`MASK_SETTERS`]）、RCString 句柄族三态
//!   （[`RcPool`]/[`str_setter_apply`]）、float→byte 钳位（[`float_to_byte_crt`]，
//!   FUN_6f7712e0 CRT 转换体语义）与颜色四元组→ARGB dword 消费
//!   （[`color_argb_dword`]）；
//! - [`super::apply`]（E-0088）：INHERITS 施加（模板态→宿主态的整行拷贝消费方，
//!   E-0053 施加函数体 33 槽 + E-0027 施加链）。
//!
//! 证据链：
//! - **E-0085 事实④**（152 体 setter 逐体分类表 §四）：Backdrop 面 `+0x50`
//!   旗标 {1,2,4,8} + 值域 `+0x84..+0x9c`；FontString/TextFrame 面 `+0x190`
//!   位掩码 {1,2,4,8,0x10,0x20,0x40,0x80,0x100} + 值域 `+0x194..+0x1f8`
//!   （FontHeight 单值/三组颜色四元组/JustOffset/ShadowOffset/串 intern/FontFlags
//!   ——TextFrameHandlers.cpp tag）；EditBox 面（EditBoxHandlers.cpp tag）同掩码
//!   复用；其余小对象面 +0x104/+0x110/+0x114/+0x11c/+0x1ac/+0x1b0/+0x1b8/+0x21c
//!   各旗标掩码（152 行表 mask 标记列逐体转录，含 MENU/POPUPMENU/LISTBUTTON 自有
//!   旗标字）。串 setter 三态=守卫直赋（STRSET×21）/先清后赋（STRSET_CLEAR×15）/
//!   赋值+位旗标（STRSET_FLAG×5），全部经 FUN_6f051310 引用计数句柄赋值本体
//!   （释旧[对象 +8 经 vtable[+8]]→查/建计数节点[节点 +0x4 递增]→挂新句柄）。
//! - **E-0100 事实②**：FUN_6f7712e0 = CRT 风格 float→int64 转换体（0x433 魔数、
//!   向零取整；NaN/溢出路径走 FUN_6f77147d）——ARGB 包式字节 = C 强转截断语义。
//! - **E-0085 事实②**：颜色文法 `R,G,B[,A]`、A 缺省 1.0、逐字节
//!   `(((r<<8|g)<<8|b)<<8|a)` 包 dword——文法层 [`super::value::parse_color`]
//!   产出 [`ColorValue`]（A 缺省在文法层补 1.0），本模块消费为单槽 ARGB dword。
//!
//! 面→型归属：[`MaskFace::type_name`] 按 E-0085 §五「处理器→被调联表」的属性
//! bit 列（bit↔类型注册槽位同一性，E-0052 事实③/E-0066；`ATTR_ENTRIES` 静态表）。
//!
//! 未证不实现（doc 注记）：
//! - DAT_6fbb9aa8 短表运行时填充方（E-0100 留开）；
//! - 运行时行为（对象构造、vtable 释旧真实调用、计数节点分配——以纯数据模型表达）；
//! - MASK_SET4 四值槽的值编码（4 dword 为处理器四实参直存，实参语义未逐体取证，
//!   本模块按 `u32` 直存不做解释）；
//! - STRSET 族空串守卫命中后的空值落点（是否清句柄）未逐体取证——模型以
//!   「空串不落新值」表达，先清后赋态的先清步独立保留；
//! - MENU 面 `|=3` 组合位（0x6f08c0f0）的逐属性归属（MenuItemHeight/
//!   MenuFontHeight/MenuBorder 三名共体 0x6f08bcf0，三名→三 setter 的对应序
//!   未在 E-0085 表内单列）。

/// RCString 句柄赋值本体 VA（FUN_6f051310，E-0085 §四 RCASSIGN 行）。
pub const RC_ASSIGN_VA: u32 = 0x6f05_1310;
/// CRT float→int64 转换体 VA（FUN_6f7712e0=`__ftol2`，E-0100 事实②+E-0234
/// g..j 定谳确认）。
pub const FLOAT_TO_I64_VA: u32 = 0x6f77_12e0;
/// CRT 精度回退路径 VA（FUN_6f77147d——NaN/溢出路径，E-0100 事实②）。
pub const FLOAT_FALLBACK_VA: u32 = 0x6f77_147d;
/// CRT 魔数包表 VA（`movd xmm5,[0x6fa5ab10]` 载入 `{0x433,0x43f}` 双 dword——
/// 0x433=2^51 魔数即 E-0100「0x433 魔数」在档字节）。
pub const CRT_MAGIC_PACK_VA: u32 = 0x6fa5_ab10;

// ===== 子模块（2026-11-14 规范一致性重构续班拆出；crate::fdf::fields::* 经 re-export 路径零变） =====

pub mod convert;
pub mod listboxitem_apply;
pub mod masks;
pub mod rcstring;
pub mod text_apply;

pub use convert::*;
pub use listboxitem_apply::*;
pub use masks::*;
pub use rcstring::*;
pub use text_apply::*;
