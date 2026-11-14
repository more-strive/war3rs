/// CListBoxWar3 ctor `FUN_6f288a90`（主/次 vftable 双写；基 ctor
/// `FUN_6f0bddc0`=CControl 级）。
pub const LISTBOXWAR3_CTOR: u32 = 0x6f28_8a90;
pub const CONTROL_BASE_CTOR: u32 = 0x6f0b_ddc0;
/// 槽72 行帧数组（重）构建体 `FUN_6f28df10`。
pub const SLOT72_REBUILD: u32 = 0x6f28_df10;
/// 扩容薄壳 `FUN_6f29c320`（E-0198 ②：= `FUN_6f28cb70`+`FUN_6f29a1a0`）。
pub const GROW_SHELL: u32 = 0x6f29_c320;
pub const GROW_INNER_A: u32 = 0x6f28_cb70;
pub const GROW_INNER_B: u32 = 0x6f29_a1a0;
/// 行帧工厂 `FUN_6f28d830`（E-0198 ②：CListBoxWar3.cpp:0x104 =
/// `Ordinal_401(0x1f8, …, 0x104)` + `FUN_6f288a20`；主表 slot74/
/// vt+0x128）。
pub const ROW_FACTORY: u32 = 0x6f28_d830;
pub const ROW_FACTORY_ALLOC_SIZE: u32 = 0x1f8;
pub const ROW_FACTORY_LINE: u32 = 0x104;
pub const ROW_FACTORY_TAIL: u32 = 0x6f28_8a20;
/// 行帧事件接线族（FUN_6f29a8f0(3)/FUN_6f29a950(4)/FUN_6f0bf290(5)；
/// E-0070 FUN_6f29aa70/9a980 同带）。
pub const WIRE_KEY3: u32 = 0x6f29_a8f0;
pub const WIRE_KEY4: u32 = 0x6f29_a950;
pub const WIRE_KEY5: u32 = 0x6f0b_f290;
/// 行帧挂接 `FUN_6f0bea20`。
pub const MOUNT: u32 = 0x6f0b_ea20;
/// 锚点装配族（E-0140 族）。
pub const ANCHOR_A: u32 = 0x6f0b_d7c0;
pub const ANCHOR_B: u32 = 0x6f0b_d960;
pub const ANCHOR_C: u32 = 0x6f0b_d8a0;
/// 目标行数 CRT float→int64 转换（E-0100 事实②）。
pub const FLOAT_TO_INT64: u32 = 0x6f77_12e0;
/// CListBoxWar3 槽60 覆写（delta&1 → +0x224/+0x228 遍历逐行 vt[67]，
/// E-0169 ⑤/摘要位测试表）。
pub const LISTBOX_FOCUS_OVERRIDE: u32 = 0x6f29_8bb0;

// ---- 数据面槽位（活档直读，E-0169 ⑦） ----
/// slot85 全不选薄壳（vt[83](-1,0)）。
pub const SLOT85_DESELECT_ALL: u32 = 0x6f28_d060;
/// slot86 真插入 / slot87（E-0160）。
pub const SLOT86_TRUE_INSERT: u32 = 0x6f28_be80;
pub const SLOT87: u32 = 0x6f28_be60;
/// slot88 CListBoxDataWar3 构造（0x48B+串拷→vt[86]）。
pub const SLOT88_DATA_CTOR: u32 = 0x6f28_c0c0;
/// slot90 SetData（+0x1e8 链步进→node+0xc 引用转移→+0x210=1）。
pub const SLOT90_SET_DATA: u32 = 0x6f2a_0e80;

// ---- ctor 初始值（E-0169 ⑦ 摘要 §8 钉值；位形为权威——浮点标签按
// from_bits 派生，档内「0.0125f」为取整笔误勘误见档尾消费注记） ----
/// +0x200..0x20c 初始浮点×4（位形 0x3c570a3d=0.013125f；档内标签
/// 0.0125f 系取整笔误，以活档位形为准）。
pub const INIT_FLOAT_QUAD: f32 = f32::from_bits(0x3c57_0a3d);
pub const INIT_FLOAT_QUAD_BITS: u32 = 0x3c57_0a3d;
/// +0x230 行距 0.02f（位形 0x3ca3d70a；E-0163 槽78 同字段互证）。
pub const ROW_PITCH: f32 = f32::from_bits(0x3ca3_d70a);
pub const ROW_PITCH_BITS: u32 = 0x3ca3_d70a;
/// CListBoxItem ctor 域B 初始位组合（E-0169 ④）。
pub const ROW_FRAME_INIT_DOMAIN_B: u32 = 0x111;
/// +0x1f8 页哨兵 -1。
pub const PAGE_SENTINEL: i32 = -1;

// ---- 字段偏移 ----
pub const OFF_DIRTY: usize = 0x210;
pub const OFF_ROW_COUNT: usize = 0x224;
pub const OFF_ROW_ARRAY: usize = 0x228;
/// +0x1e8/+0x1ec 侵入链头哨兵（E-0160 链）。
pub const OFF_INVADER_HEAD: [usize; 2] = [0x1e8, 0x1ec];
pub const OFF_PAGE_SENTINEL: usize = 0x1f8;
pub const OFF_ROW_PITCH: usize = 0x230;

/// 行帧类 CListBoxItem ctor（vftable 名直证）。
pub const ROW_FRAME_CTOR: u32 = 0x6f0a_c870;
/// 行帧三创建点（E-0169 ⑦：恰 3）。
pub const ROW_FRAME_CREATE_SITES: [(u32, &str); 3] = [
    (0x6f08_eb00, "FrameDef.cpp:0x4b 工厂=LISTBOXITEM 类型注册"),
    (0x6f0a_d240, "CListBox.cpp:0x6b InsertItem"),
    (0x6f0b_2f70, "CMenu.cpp:0x34 AddItem"),
];
