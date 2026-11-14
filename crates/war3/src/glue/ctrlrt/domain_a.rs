/// bit0 焦点位（E-0074 三线+槽67 证）。
pub const FOCUS: u32 = 1;
/// bit1 active/激活显示态。
pub const ACTIVE: u32 = 2;
/// bit2 按下位。
pub const PRESSED: u32 = 4;
/// bit3 按住跟踪位（命中门 域B(8)∧域A(8)）。
pub const HOLDING: u32 = 8;
/// bit4 高亮/悬停位（MouseEnter/Leave + fire 0x40090066）。
pub const HOVER: u32 = 0x10;
/// bit5 可见位（SetVisible；80 set/82 clear 站=最大众位）。
pub const VISIBLE: u32 = 0x20;
/// bit6 CEditBox 带内部位。
pub const EDITBOX_INNER: u32 = 0x40;
/// bit7+ 无写站（E-0169 ③口径）。
pub const NO_WRITER_ABOVE: u32 = !0x7f;
