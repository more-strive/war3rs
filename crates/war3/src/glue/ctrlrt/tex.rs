/// `FUN_6f0c0090(name,param)` = CSimpleTexture::SetTexture。
pub const SET_TEXTURE: u32 = 0x6f0c_0090;
/// 次表槽60 `FUN_6f0c0190` = SetTexture(0,+0x88) = 卸载。
pub const SUB_SLOT60_UNLOAD: u32 = 0x6f0c_0190;
/// CSimpleTexture 析构 `FUN_6f0bfea0`（vftable 名直证，同调卸载）。
pub const DTOR: u32 = 0x6f0b_fea0;
/// 重复纹理警告体 `FUN_6f0c9060`（E-0198 ①：`FUN_6f0c5f90(1,&x)` +
/// 警告串「Warning, trying to add duplicate texture "%s" in context
/// %d!」；SetTexture 名非空分支尾调）。
pub const DUPLICATE_WARN: u32 = 0x6f0c_9060;
/// 纹理缓存查找 `FUN_6f0c90d0`（E-0198 ①：`DAT_6fbba110` 掩码门 →
/// `DAT_6fbba108+8+(hash&mask)*0xc` 桶走查；SetTexture 释旧路径前置）。
pub const CACHE_LOOKUP: u32 = 0x6f0c_90d0;
/// 释放+尺寸计算体 `FUN_6f0c0b40`（E-0198 ①；次槽67 的 0x80 缓冲文本
/// 更新被调体——逐体内部不转录，调用形状承载）。
pub const RELEASE_AND_SIZE: u32 = 0x6f0c_0b40;
/// 光标/背景子件跳表分发体 `FUN_6f09b830`（E-0198 ①：jumptable 未恢
/// 复，如实记——MouseEnter 被调面）。
pub const CURSOR_JUMPTABLE: u32 = 0x6f09_b830;
/// 次槽67 尺度 setter `FUN_6f0c0d90`（+0x60 尺度、ε=2.3841858e-07、
/// `FUN_6f0bd7e0` 装配、+0x8c 非零→0x80 缓冲文本更新；尾调
/// `FUN_6f771125`=CRT 栈 cookie 校验，E-0127 收口）。
pub const SUB_SLOT67_SCALE: u32 = 0x6f0c_0d90;
/// 次表槽66 矩形 getter（+0x44..50 四浮点/+0x54 有效门；与
/// [`crate::fdf::layout::LAYOUTFRAME_VTABLE`] 槽4 同址=E-0140
/// CLayoutFace 同构）。
pub const SUB_SLOT66_RECT: u32 = 0x6f0b_ce10;
/// SetTexture 三调用方——SetupFrame 装配体 `FUN_6f096610`
/// （SetupFrame.cpp:0x63f）真安装站。
pub const INSTALL_SITE_SETUPFRAME: u32 = 0x6f09_66cb;
/// 三调用方——析构带释旧站。
pub const RELEASE_SITE_DTOR: u32 = 0x6f0b_fee9;
/// 三调用方——次表槽60 卸载站。
pub const RELEASE_SITE_UNLOAD: u32 = 0x6f0c_0198;

/// +0x84 纹理名 RCString 句柄。
pub const OFF_NAME_HANDLE: usize = 0x84;
/// +0x88 纹理参数。
pub const OFF_TEX_PARAM: usize = 0x88;
/// 次表宿主基（this+0xb4 起）。
pub const SUB_HOST_BASE: usize = 0xb4;
/// 次槽67 尺度字段（+0x60）。
pub const OFF_SCALE: usize = 0x60;
/// 次槽67 尺度 ε（浮点比较阈）。
pub const SCALE_EPSILON: f32 = 2.384_185_8e-7;
/// RCString intern/释放的文件签名（Ordinal_507 0x77 / Ordinal_403
/// 0x73 调用形实参）。
pub const FILE_TAG: &str = "CSimpleRender.cpp";
