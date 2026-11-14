//! w3e 读翼新增锚（E-0212 刀15 定谳；Game.dll VA）。

/// .w3e 走查体（FUN_6f702d60(FUN_6f743bf0, ctx, 0) 回调接线）。
pub const FN_WALK: u32 = 0x6f72f180;
/// 读写分流体（in_EDX!=0 → 写翼，=0 → 读翼）。
pub const FN_DISPATCH: u32 = 0x6f743bf0;
/// 读翼（load：逐字节魔法+版本门+头/tile 读体调用）。
pub const FN_LOAD: u32 = 0x6f72ee70;
/// 写翼（save：硬编码 ver 11 逐字节写出；读↔写域序互证）。
pub const FN_SAVE: u32 = 0x6f73a160;
/// 头读体（tileset 字母/旗/计数/ids/引用集/宽高/v>10 双 u32）。
pub const FN_HEADER_READER: u32 = 0x6f733230;
/// tile 读体（宽高消费 w-1/h-1 → ctx+0xb4/0xb8；逐 tile 字段读）。
pub const FN_TILE_READER: u32 = 0x6f733490;
/// v≥0xb tile 字段读（2B+2B+1B+1B+1B）。
pub const FN_TILE_FIELDS_V11: u32 = 0x6f743820;
/// 魔法查表 @（4B，写翼逐字节写出=「W3E!」）。
pub const DAT_MAGIC: u32 = 0x6fa583ac;
