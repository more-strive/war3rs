//! CGlueMgr 主 vtable 57 槽全值与槽语义（E-0059，零桥探针
//! `evidence/summaries/e0059-vtable-slots.txt`；表基址 0x6f97c3f8，表尾 .rdata）。
//!
//! RTTI：COL{sig=0, offset=0xb4, cd=0, td=0x6fb89eec, chd=0x6fa80140} →
//! `.?AVCGlueMgr@@`（与 rtti.rs 基建逐字段一致，E-0031）。前 42 槽与 E-0008 逐值
//! 一致（42/42 自检在案）。
//!
//! 已定名槽的语义注记按 E-0059 事实②；**槽14-24 = 11 个同形纯尾跳族**
//! （`MOV EAX,[ECX]; JMP [EAX+0x10]` = 虚拟重派发到本对象槽 4；槽 17 另有
//! DAT_6fbb9d84 重定向 this）。事件语义名沿 E-0059 未决①留开（接 E-0087 面）。

/// CGlueMgr 主 vtable VA（E-0059/E-0004b 真主表）。
pub const GLUEMGR_VTABLE_VA: u32 = 0x6f97_c3f8;
/// 槽位数。
pub const GLUEMGR_SLOT_COUNT: usize = 57;
/// RTTI CompleteObjectLocator VA（vtable -4）。
pub const GLUEMGR_COL_VA: u32 = 0x6fb8_9eec;

/// 屏幕工厂链（E-0059 事实③闭合）：就绪门 → 工厂体 → 构建器 → 槽55 初始化。
pub const FACTORY_GATE_VA: u32 = 0x6f09_09c0;
/// 工厂体（取 `this+0x100` 构建器指针，空则 FUN_6f0516f0+FUN_6f090e30 惰性解析）。
pub const FACTORY_BODY_VA: u32 = 0x6f09_0750;
/// 全局对象获取（就绪位 `+0x48 & 2` 判定输入）。
pub const READY_OBJECT_VA: u32 = 0x6f06_aef0;
/// ScoreScreen 跳过对（音频会话挂接，E-0059；枚举 0xc 专有分支，E-0008）。
pub const SCORESCREEN_SKIP_A: u32 = 0x6f33_92c0;
pub const SCORESCREEN_SKIP_B: u32 = 0x6f2c_2720;

/// E-0059 全 57 槽值（探针逐槽实录；前 42 与 E-0008 一致）。
pub const GLUEMGR_SLOTS: [u32; GLUEMGR_SLOT_COUNT] = [
    0x6f03_1fb0, // 0  标量删除析构 shim
    0x6f2a_df70, // 1  标量析构
    0x6f05_6af0, // 2  CObserver 事件注册
    0x6f09_b470, // 3  事件分发器（基线转发 this+0x20 对象其表+0xc，E-0064）
    0x6f09_91f0, // 4  尾跳族重派发目标槽
    0x6f05_6300, // 5
    0x6f09_ca30, // 6
    0x6f09_d000, // 7
    0x6f09_cf10, // 8
    0x6f09_9210, // 9  递归渲染/事件分发主槽
    0x6f0a_22b0, // 10
    0x6f2d_8110, // 11 渲染覆写（3D 背景分支后转发基类）
    0x6f2d_7e50, // 12 thunk
    0x6f0a_2270, // 13
    0x6f09_ba20, // 14 尾跳族①
    0x6f09_ba70, // 15 尾跳族
    0x6f09_ba40, // 16 尾跳族
    0x6f09_ba50, // 17 尾跳族（DAT_6fbb9d84 重定向 this）
    0x6f09_ba30, // 18 尾跳族
    0x6f09_ba80, // 19 尾跳族
    0x6f09_b7e0, // 20 尾跳族
    0x6f09_b9b0, // 21 尾跳族
    0x6f09_b9c0, // 22 尾跳族
    0x6f09_b9d0, // 23 尾跳族
    0x6f09_b9a0, // 24 尾跳族
    0x6f09_baf0, // 25 键盘焦点安装
    0x6f09_b960, // 26 键盘焦点释放
    0x6f0c_a340, // 27 拆除（管理器 CScreenFrame 层：声音句柄组释放；屏幕族基拆是 0x6f0a1f40，E-0064 勘精）
    0x6f0c_a310, // 28 当前屏全局 DAT_6fbba11c 写
    0x6f0c_a330, // 29 当前屏全局清
    0x6f09_bab0, // 30（屏幕族槽30=入场 thunk，族基线；CGlueMgr 此槽语义未单列）
    0x6f09_b8b0, // 31 子链递归广播三族
    0x6f09_b8e0, // 32 子链递归广播三族
    0x6f09_b7f0, // 33 子链递归广播三族（焦点移交消费，E-0061）
    0x6f09_b830, // 34 向 this+0x38 父对象上冒
    0x6f09_b860, // 35 向 this+0x38 父对象上冒
    0x6f09_ba00, // 36 段成员（E-0059：36-45 空体x8+槽43 return 1，逐槽不细分）
    0x6f09_ba10, // 37 段成员（E-0059：36-45 空体x8+槽43 return 1，逐槽不细分）
    0x6f09_ba90, // 38 段成员（E-0059：36-45 空体x8+槽43 return 1，逐槽不细分）
    0x6f09_b9e0, // 39 段成员（E-0059：36-45 空体x8+槽43 return 1，逐槽不细分）
    0x6f09_b9f0, // 40 段成员（E-0059：36-45 空体x8+槽43 return 1，逐槽不细分）
    0x6f09_b7d0, // 41 段成员（E-0059：36-45 空体x8+槽43 return 1，逐槽不细分）
    0x6f09_bae0, // 42 段成员（E-0059：36-45 空体x8+槽43 return 1，逐槽不细分）
    0x6f09_bad0, // 43 return 1
    0x6f09_bb30, // 44 段成员（E-0059：36-45 空体x8+槽43 return 1，逐槽不细分）
    0x6f09_bb50, // 45 段成员（E-0059：36-45 空体x8+槽43 return 1，逐槽不细分）
    0x6f0a_20f0, // 46 边界矩形（写 +0xb0 位2）
    0x6f0a_1f80, // 47 内衬矩形（写 +0xb0 位3）
    0x6f09_b940, // 48 return 0
    0x6f09_85e0, // 49 return 0
    0x6f09_aa20, // 50 return 0
    0x6f09_9a50, // 51 全局点读取
    0x6f09_a320, // 52 可见位对（+0xb0 位0）
    0x6f09_d450, // 53 可见位对
    0x6f0a_1870, // 54 卸载槽（+0xd8(1)，E-0008 旧屏卸载同槽）
    0x6f0a_1960, // 55 FDF 初始化槽基线（return 1；屏幕族逐屏覆写见 overrides）
    0x6f0a_2040, // 56 命中/坐标换算
];

/// 已定名槽语义（E-0059 事实②；未定名槽返回 `None`——语义名不许猜）。
pub fn slot_semantic(slot: usize) -> Option<&'static str> {
    Some(match slot {
        0 => "标量删除析构 shim（(**(this_vt+4))(1)）",
        1 => "标量析构",
        2 => "CObserver 事件注册",
        3 => "事件分发器（基线转发 this+0x20 对象其表+0xc）",
        4 => "尾跳族重派发目标槽",
        9 => "递归渲染/事件分发主槽（槽46 边界/槽47 内衬/槽11-13 渲染族/子链递归）",
        11 => "渲染覆写（3D 背景分支后转发基类）",
        12 => "thunk",
        14..=24 => "纯尾跳族（MOV EAX,[ECX]; JMP [EAX+0x10] 重派发槽4）",
        25 => "键盘焦点安装",
        26 => "键盘焦点释放",
        27 => "拆除（管理器 CScreenFrame 层，声音句柄组释放）",
        28 => "当前屏全局 DAT_6fbba11c 写",
        29 => "当前屏全局 DAT_6fbba11c 清",
        31 | 32 | 33 => "子链递归广播三族",
        34 | 35 => "向 this+0x38 父对象上冒",
        43 => "return 1",
        46 => "边界矩形（写 +0xb0 位2）",
        47 => "内衬矩形（写 +0xb0 位3）",
        48 | 49 | 50 => "return 0",
        51 => "全局点读取",
        52 | 53 => "可见位对（+0xb0 位0；极性未证）",
        54 => "卸载槽（+0xd8(1)）",
        55 => "FDF 初始化槽基线（return 1）",
        56 => "命中/坐标换算",
        _ => return None,
    })
}

/// E-0059 新锚全局（帧字段图另见 e0059-vtable-slots.txt 摘要）。
pub const CURRENT_SCREEN_GLOBAL_VA: u32 = 0x6fbb_a11c;
/// 焦点持有者全局。
pub const FOCUS_HOLDER_GLOBAL_VA: u32 = 0x6fbb_9d98;
/// 广播③接管者全局。
pub const BROADCAST_TAKEOVER_GLOBAL_VA: u32 = 0x6fbb_9d8c;
/// 槽17 重定向对象全局（模态嫌疑，未证）。
pub const SLOT17_REDIRECT_GLOBAL_VA: u32 = 0x6fbb_9d84;
