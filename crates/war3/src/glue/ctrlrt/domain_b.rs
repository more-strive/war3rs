/// bit1/bit2 CScrollBar ctor 初始位+条件对。
pub const SCROLLBAR_INIT_A: u32 = 2;
pub const SCROLLBAR_INIT_B: u32 = 4;
/// bit3 观察者挂接位（FUN_6f0bf060 挂 0x40090067→set(8)；摘尽 clear）。
pub const OBSERVER_ATTACHED: u32 = 8;
/// bit4 行插入态门（InsertItem/AddItem→clear(0x10)+set(0x200)）。
pub const ROW_INSERT: u32 = 0x10;
/// bit5 分层装配位（this+0x170 非零→set；槽66 0x20→卸载消费）。
pub const LAYERED_ASSEMBLY: u32 = 0x20;
/// bit7 模态/锁定位（133 站；焦点获取阻断门）。
pub const MODAL_LOCK: u32 = 0x80;
/// bit9 装配链位（FDF 旗标字 +0x18c 的 0x200 条件置/清——装配步
/// `FUN_6f093e40`＝[`super::style::transfer_style_bits`]）。**类域名**（E-0325
/// 增补十二事实㊿ 定谳）：按钮类域＝ControlStyle AUTODOWN（名表类位 3；置位时
/// 槽66 外态按下回落 `0x66` Up）；同位异名 SHIFTDESELECT@15／EXCLUSIVE@14 按帧
/// 类域分流——位常量保持类中性名。
pub const ASSEMBLY_BIT9: u32 = 0x200;
/// bit10 装配链位（同形；类域名 ATLEASTONE@14）。
pub const ASSEMBLY_BIT10: u32 = 0x400;
