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
/// bit9/bit10 装配链位（FDF 旗标字 +0x18c 条件置/清）。
pub const ASSEMBLY_BIT9: u32 = 0x200;
pub const ASSEMBLY_BIT10: u32 = 0x400;
