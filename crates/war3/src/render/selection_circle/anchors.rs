//! 选圈线证据锚（E-0264 增补节 ⑧⑤：Tokenizer 虚表反索、SelectionCircle 串普查、CUnit vt 呈现域
//! 槽位）。仅作证据锚与字节门对象，不含运行期值。

/// 节名／键串 'SelectionCircle'@0x6f989524。
pub const STR_SELECTIONCIRCLE: u32 = 0x6f98_9524;

/// `CSelectionCircleTokenizer` 虚表（vt−4＝COL）。
pub const VT_SELECTION_CIRCLE_TOKENIZER: u32 = 0x6f98_a548;
/// 其 RTTI 类描述符（`[vt-4]`）。
pub const COL_SELECTION_CIRCLE_TOKENIZER: u32 = 0x6fa8_64e8;
/// 其 RTTI 类型描述符（`[COL+0xc]`；名串在 `[TD+8]`）。
pub const TD_SELECTION_CIRCLE_TOKENIZER: u32 = 0x6fb8_d468;
/// RTTI 类名。
pub const RTTI_SELECTION_CIRCLE_TOKENIZER: &str = ".?AVCSelectionCircleTokenizer@@";
/// 标量 deleting dtor（虚表唯一槽 `+0x00`）。
pub const FN_TOKENIZER_DTOR: u32 = 0x6f31_e790;
/// 基析构（dtor 体内首调）。
pub const FN_TOKENIZER_BASE_DTOR: u32 = 0x6f31_c360;
/// Storm 释放导入（dtor 位 1 → `Storm 0x6f1205ce(对象,…,-1,0)`）。
pub const STORM_FREE: u32 = 0x6f12_05ce;
/// 虚表槽（遇首个非 `.text` 值止——恰 1 槽）。
pub const TOKENIZER_VT_SLOTS: [u32; 1] = [FN_TOKENIZER_DTOR];

/// 'SelectionCircle' 串全镜像 dword 引用站数（E-0262 事实⑦「39 站」按全镜像 dword 口径复查＝45）。
pub const SELECTIONCIRCLE_CENSUS_SITES: u32 = 45;
/// 上述 45 站的宿主函数（31 个，升序；逐站语义沿留未逐）。
pub const SELECTIONCIRCLE_CENSUS_HOSTS: [u32; 31] = [
    0x6f33_5e90,
    0x6f33_6bd0,
    0x6f33_6bf0,
    0x6f33_6c10,
    0x6f35_efb0,
    0x6f36_3d50,
    0x6f36_4120,
    0x6f36_6ba0,
    0x6f36_c960,
    0x6f37_1aa0,
    0x6f37_4e60,
    0x6f39_26c0,
    0x6f3b_37f0,
    0x6f63_5d00,
    0x6f63_7360,
    0x6f63_7400,
    0x6f63_7520,
    0x6f63_7540,
    0x6f63_7730,
    0x6f63_d570,
    0x6f63_def0,
    0x6f67_40d0,
    0x6f67_a0e0,
    0x6f67_a100,
    0x6f67_a1e0,
    0x6f67_a2e0,
    0x6f67_bcf0,
    0x6f68_0070,
    0x6f68_0220,
    0x6f70_3a70,
    0x6f74_da00,
];
/// 普查内五宿主的站数（半径体／队色总装／分档体／三圈管理器／叠层创建）。
pub const SELECTIONCIRCLE_HOST_SITE_COUNTS: [(u32, u32); 5] = [
    (0x6f63_5d00, 1),
    (0x6f33_5e90, 3),
    (0x6f70_3a70, 3),
    (0x6f67_a2e0, 4),
    (0x6f74_da00, 1),
];

/// CUnit vt 呈现域槽（静态 §2）。**槽位勘误**：E-0264 t1 旧记「+0x8c=FUN_653150」有误——
/// `FUN_6f653150` 实占 **+0x88**（态值包装 `FUN_6f6a0b10`＋`FUN_6f67a100(unit,-1)`）；
/// **+0x8c＝`FUN_6f67bb90`** 真态设体（态值域 `unit+0x2e0`，与 E-0265 勘误对合）。
pub const CUNIT_VT_PRESENTATION_SLOTS: [(u32, u32); 7] = [
    (0x064, 0x6f66_88d0),
    (0x088, 0x6f65_3150),
    (0x08c, 0x6f67_bb90),
    (0x098, 0x6f63_56e0),
    (0x0ec, 0x6f66_8670),
    (0x12c, 0x6f66_7a40),
    (0x130, 0x6f66_7b40),
];
