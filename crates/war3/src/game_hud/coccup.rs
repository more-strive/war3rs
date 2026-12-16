//! 载货占用界面 COccupUI／COccupGrid 纯核（E-0264 增补八〔第 103 轮
//! RENDER-COCCUP-W〕/九〔第 106 轮 RENDER-OCCUP-W2〕/十〔第 109 轮
//! OCCUP-ORDER-EV〕消费；COCCUP-W 纯消费写码窗·世界渲染台账第 120 轮；
//! 零 REA job、零 War3.exe 启动/attach、零运行期探针）。
//!
//! 权威面＝`docs/evidence/e0264.md` 增补八/九/十；验收向量＝四摘要
//! （`evidence/summaries/render-ev103-occup-fam.txt`／render-ev103b-trigger-ctx
//! ／render-occup-w2-owner／occup-order-ev-cargo.txt 2643 行全文转录，
//! sha256 见套件钉值）；站级转录源＝`evidence/parsers/probe_occup_order_ev_cargo.py`
//! 摘要 §B/§B2/§C/§D/§D2/§D3 与 `.local/occup-order-ev/`、
//! `.local/render-occup-w2/` 反汇编留盘件。
//!
//! 五块（任务书 ①–④）：
//! 1. 类身份/注册/广播常量（§identity）——增补八 A/C/D。
//! 2. 门体谓词（§gates）——g1/g2/g5 体转录纯函数；g3/g4/g6 以显式入参
//!    承载（体未全闭或雾链未档，不猜）。
//! 3. [`COccupGrid`]（§grid）——点亮体 FUN_6f3b1d80 三步＋增容体
//!    FUN_6f3b1630 全形（几何式/销毁臂/数组取整臂/逐格布局）。
//! 4. slot28 每帧刷新（§slot28）——六段流＋六门＋钳制数学＋显/隐站序
//!    （comiss 语义逐站；轴名中性——见任务记录 U-1）。
//! 5. [`CargoInstance`]（§cargo）——十槽布局＋drop_one/drop_for 两算法
//!    ＋单位运输尺寸＋订单带落点规则＋三显示触发。
//!
//! 边界（任务书「不做」）：CAgentTimer 计时域（FUN_6f043700/Start/到期投递
//! ＝E-0231 域）只记撤站/布防旗不建模；FUN_6f46f440 缺省臂走查、g1 两旗
//! 业务名、FUN_6f38e220 缺省粒度、FUN_6f03d790 位置填充、feb0 中段发射臂
//! （R113/R117/R118 调用语境已档）全部沿留；运行期值零承载。

// ─────────────────────────
// §identity 类身份与注册/广播链（增补八 A/C/D）
// ─────────────────────────

/// COccupUI vt（statusbar 既有 `OCCUP_UI_VT` 同值只读引用）。
pub const COCCUP_UI_VT: u32 = super::statusbar::OCCUP_UI_VT;
/// COccupUI ctor（statusbar 既有 `OCCUP_UI_CTOR_VA` 同值只读引用）。
pub const COCCUP_UI_CTOR_VA: u32 = super::statusbar::OCCUP_UI_CTOR_VA;
/// COccupUI COL（vt−4；sig=0→TD→CHD numBase=3）。
pub const COCCUP_UI_COL: u32 = 0x6fa8_745c;
pub const COCCUP_UI_TD: u32 = 0x6fb8_e0e4;
pub const COCCUP_UI_CHD: u32 = 0x6fa8_7470;
/// COccupUI 基链深度（CHD numBase=3：COccupUI→CSimpleFrame→CLayoutFrame）。
pub const COCCUP_UI_BASE_DEPTH: u32 = 3;
/// COccupGrid vt／COL（27 槽；虚表紧邻 COccupUI COL）。
pub const COCCUP_GRID_VT: u32 = 0x6f99_2f68;
pub const COCCUP_GRID_COL: u32 = 0x6fa8_90b8;
/// COccupGrid ctor（155B/37 条；站 0x6f3831d1 写 vt）。
pub const GRID_CTOR_VA: u32 = 0x6f38_31a0;
/// ctor 写 vt 站。
pub const GRID_CTOR_VT_SITE: u32 = 0x6f38_31d1;
/// COccupGrid 子管理器槽（COccupUI.+0x128；statusbar 既有值只读引用）。
pub const OCCUP_UI_SUBMGR_OFF: u32 = super::statusbar::OCCUP_UI_SUBMGR_OFF;
/// slot28（vt+0x70）实现体＝绑定单位每帧刷新（661B/201 条；全 .rdata
/// dword 引用恰 1＝本槽）。
pub const SLOT28_BODY_VA: u32 = 0x6f3a_bb40;
pub const SLOT28_LEN: usize = 661;
pub const SLOT28_INSNS: usize = 201;
/// slot28 体前 8B（摘要 occup §D 头 `pre=ffa02c010000cccc`＝体址前 8B：
/// 上一体尾跳 `jmp [eax+0x12c]`＋int3 填充；体自 0x6f3abb40 `55 8b ec…` 起）。
pub const SLOT28_PRE: [u8; 8] = [0xff, 0xa0, 0x2c, 0x01, 0x00, 0x00, 0xcc, 0xcc];
/// slot28 prologue 16B（fam 摘要 §B `prologue 558bec83ec24568bf1578bbe24010000`）。
pub const SLOT28_PROLOGUE: [u8; 16] = [
    0x55, 0x8b, 0xec, 0x83, 0xec, 0x24, 0x56, 0x8b, 0xf1, 0x57, 0x8b, 0xbe, 0x24, 0x01, 0x00, 0x00,
];
/// slot28 站：六门任一败→`[+0x90]=0`＋vt+0x64 隐。
pub const SLOT28_HIDE_SITE: u32 = 0x6f3a_bda2;
/// slot28 站：全过→`[+0x90]=1`＋vt+0x68 显。
pub const SLOT28_SHOW_SITE: u32 = 0x6f3a_bd8e;
/// slot28 尾 A（'Acar'/活性链败→解绑）与尾 B（绑定引用/TRef/'lga+' 败→解绑）。
pub const SLOT28_TAIL_A_SITE: u32 = 0x6f3a_bdba;
pub const SLOT28_TAIL_B_SITE: u32 = 0x6f3a_bdc8;
/// 绑定引用槽（COccupUI.+0x124＝TRef 容器）。
pub const BIND_REF_OFF: u32 = 0x124;
/// 'lga+' Agile tag（LE 立即数；`cmp [eax+0xc], 0x2b61676c`）。
pub const LGA_TAG: u32 = 0x2b61_676c;
/// 4CC 键（BE 读形——`mov eax,imm32` 后按大端字节序读出）。
pub const ACAR_KEY: u32 = u32::from_be_bytes(*b"Acar"); // 0x41636172
pub const ADRO_KEY: u32 = u32::from_be_bytes(*b"Adro"); // 0x4164726f
pub const ADVC_KEY: u32 = u32::from_be_bytes(*b"Advc"); // 0x41647663
pub const BPLY_KEY: u32 = u32::from_be_bytes(*b"Bply"); // 0x42706c79

/// 'Acar' 6B 常量 getter（裸 ret 栈参共享形：调用方预推四 dummy 由
/// FUN_6f46f440 ret 0x14 一并回收；54 E8 callers）。
pub const ACAR_GETTER_VA: u32 = 0x6f57_b3b0;
/// 'Acar' getter 体（`b8 72 61 63 41 c3`）。
pub const ACAR_GETTER_BYTES: [u8; 6] = [0xb8, 0x72, 0x61, 0x63, 0x41, 0xc3];
/// 'Adro' E8 共享查键助手（22 E8 callers·零虚表引用——非槽）。
pub const ADRO_LOOKUP_HELPER_VA: u32 = 0x6f57_b390;
/// 'Adro' 类码 getter（唯一有 .rdata 虚表引用者＝vt 0x6fa1365c+0x1c 槽；
/// 与查键助手同字节体）。
pub const ADRO_CODE_GETTER_VA: u32 = 0x6f57_e580;
/// CAbilityCargoDrop vt／COL（基链 CargoDrop→SimpleSpell→Spell→Button→
/// CPower→Interfaced→CAbility·267 槽）。
pub const CARGO_DROP_VT: u32 = 0x6fa1_365c;
pub const CARGO_DROP_COL: u32 = 0x6fab_07bc;
/// CAbilityCargoDrop 订单 id 体（vt+0x308 slot194 经 thunk 0x6f418180；
/// `mov eax,0x000D0050; ret`＝imm32 LE 50 00 0d 00）。
pub const DROP_ORDER_ID_BODY_VA: u32 = 0x6f58_9260;
pub const DROP_ORDER_ID_BODY_BYTES: [u8; 6] = [0xb8, 0x50, 0x00, 0x0d, 0x00, 0xc3];
/// 'Adro' 订单 id＝"unloadall"（E-0310 Q4／E-0250 事实K·order_table 已载）。
pub const ADRO_ORDER_ID: u32 = 0xd0050;
/// 伴生订单 id（增补十一：0xd004f＝"unload"）。
pub const UNLOAD_ORDER_ID: u32 = 0xd004f;
/// 'Bply' 常量 getter（FUN_6f61be20·6B）。
pub const BPLY_GETTER_VA: u32 = 0x6f61_be20;
pub const BPLY_GETTER_BYTES: [u8; 6] = [0xb8, 0x79, 0x6c, 0x70, 0x42, 0xc3];
/// 单位能力链 4CC 分派字段 getter（ret 0x14·937 E8 callers 通用族）。
pub const UNIT_FIND_ABILITY_VA: u32 = 0x6f46_f440;
/// TRef 解析查表门（EV57 在档）。
pub const RESOLVE_TREF_VA: u32 = 0x6f03_7350;
/// 活性 Agile 门（FUN_6f037810 三跳链）。
pub const IS_LIVE_AGILE_VA: u32 = 0x6f03_7810;
/// CGameUI getter（EV57 在档；g5 内 (0,0) 形、slot28 (1) 形）。
pub const CGAMEUI_GETTER_VA: u32 = 0x6f34_f3a0;
/// 解绑清理体（E8 callers 恰 5）。
pub const UNBIND_VA: u32 = 0x6f3a_d9e0;
pub const UNBIND_CALLER_SITES: [u32; 5] = [
    0x6f39_15f2,
    0x6f3a_bdbc,
    0x6f3a_bdca,
    0x6f3b_3942,
    0x6f67_c6eb,
];
/// 绑定开关体（85B/28 条·arg→绑定/arg0→解绑）。
pub const BIND_SWITCH_VA: u32 = 0x6f67_c6a0;
/// 隐桩（push 0）/显桩（push 1）——thiscall 直调·零 vtable 槽位。
pub const HIDE_STUB_VA: u32 = 0x6f58_73c0;
pub const SHOW_STUB_VA: u32 = 0x6f58_8f70;
/// 池元素工厂（Ordinal_401(0x130, COccupUI.cpp, 0xe9)）。
pub const FACTORY_VA: u32 = 0x6f39_90c0;
/// 广播体（18 条·体零 E8·站 `ff 50 70`）。注册面站 0x6f3ac2ac＝序列首站
/// `mov eax,[ecx]`；call 真站＝0x6f3ac2ae（真字节 c7 系勘误面见消费注记）。
pub const BROADCAST_VA: u32 = 0x6f3a_c290;
pub const BROADCAST_CALL_SITE: u32 = 0x6f3a_c2ae;
pub const BROADCAST_SEQ_SITE: u32 = 0x6f3a_c2ac;
/// 广播唯一 caller 站（∈FUN_6f368480 CWorldFrameWar3::Update）。
pub const BROADCAST_CALLER_SITE: u32 = 0x6f368_a07;
/// slot16（vt+0x40）＝占用显/起卸触发体（80B/34 条·R109 勘误①）。
pub const SLOT16_BODY_VA: u32 = 0x6f58_99f0;
/// 绑定体（350B/108 条·无 CC 尾填充）。
pub const BIND_UNIT_VA: u32 = 0x6f3b_37f0;
/// 装载体（722B/255 条）。
pub const CARGO_LOAD_VA: u32 = 0x6f58_2330;
/// 装载体 [+0x74] 写站（`add [esi+0x74], FUN_6f46fbf0(cargo,1)`）。
pub const LOAD_ADD_SITE: u32 = 0x6f58_24f8;
/// 订单带体（733B/261 条 ret 0xc＋尾 int3＝734B）。
pub const ORDER_BAND_VA: u32 = 0x6f56_feb0;
/// 订单带 [+0x74] 减站。
pub const BAND_SUB_SITE: u32 = 0x6f57_0063;
/// 订单带隐桩站。
pub const BAND_HIDE_SITE: u32 = 0x6f57_0168;
/// drop_one（十槽计数递减找归零槽）／drop_for（按目标遍历删槽）。
pub const DROP_ONE_VA: u32 = 0x6f56_fba0;
pub const DROP_FOR_VA: u32 = 0x6f57_0480;
/// 五货运共享 slot197 tick 体（74B/29 条）。
pub const CARGO_TICK_VA: u32 = 0x6f57_e100;
/// 单位运输尺寸体（90B/38 条 ret 4）。
pub const CARGO_SIZE_VA: u32 = 0x6f46_fbf0;
/// slot28 读站（点亮格数＝[ebx+0x74]）与 slot16 读站。
pub const SLOT28_OCC_READ_SITE: u32 = 0x6f3a_bbc2;
pub const SLOT16_OCC_READ_SITE: u32 = 0x6f58_9a20;
/// 卸货余两减站（FUN_6f57dac0 内）。
pub const BAND_SUB_SITE_2: u32 = 0x6f57_dc65;
pub const BAND_SUB_SITE_3: u32 = 0x6f57_dda2;

// ─────────────────────────
// §gates 门体谓词（g1/g2/g5 体转录；g3/g4/g6 显式入参）
// ─────────────────────────

/// g1 谓词体（FUN_6f635190 43B/14 条·47 E8 callers；非零→slot28 隐藏支）。
pub const G1_VA: u32 = 0x6f63_5190;
/// g2＝CUnit vt+0x13c 死亡位体（0x6f671fc0 10B；E-0336 引）。
pub const G2_VA: u32 = 0x6f67_1fc0;
pub const G2_BYTES: [u8; 10] = [0x8b, 0x41, 0x5c, 0xc1, 0xe8, 0x08, 0x83, 0xe0, 0x01, 0xc3];
/// 死亡位取位（`[unit+0x5c] >> 8 & 1`）。
pub const DEATH_BIT_SHIFT: u32 = 8;
/// g4＝CUnit vt+0x100 本地玩家可见性体（FUN_6f6515f0 227B/85 条——雾支
/// FUN_6f1c0170/FUN_6f1bfd10/FUN_6f67c3f0 未建模＝谓词入参承载）。
pub const G4_VA: u32 = 0x6f65_15f0;
/// g5 谓词体（FUN_6f3597c0 40B/13 条·20 E8 callers）。
pub const G5_VA: u32 = 0x6f35_97c0;
pub const G5_PROLOGUE: [u8; 8] = [0xf4, 0x73, 0xff, 0xff, 0xc3, 0xcc, 0xcc, 0xcc];
/// g6＝3D→2D 投影体（FUN_6f358cf0·EV57/EV58：edx 8B 出参双 +inf 初值
/// ＋栈参单 out；R374 沿留 FUN_6f359220 本体维持）。
pub const G6_VA: u32 = 0x6f35_8cf0;
/// FUN_6f30e9a0（30B/9 条·`[ecx+0x610]==1` sete——增补六 C 跨域注 255 字节钉复核）。
pub const STATE_EQ1_VA: u32 = 0x6f30_e9a0;
/// g1 旗位（word[unit+0x2e] bit 0x8000——业务名运行期沿留 U-3）。
pub const G1_UNIT_FLAG: u16 = 0x8000;
/// g1 单例链（[0x6fbe4238]→[+0x34]→byte[+0x24] bit0）。
pub const G1_SINGLETON: u32 = 0x6fbe_4238;
pub const G1_GAME_OFF: u32 = 0x34;
pub const G1_FLAG_OFF: u32 = 0x24;
/// g5 CGameUI 域两字段（≠0 门）。
pub const G5_FIELD_A_OFF: u32 = 0x1ac;
pub const G5_FIELD_B_OFF: u32 = 0x1b0;

/// g1 隐藏谓词（FUN_6f635190 逐站转录）：
/// `word[unit+0x2e]&0x8000` 置位 ∧（FUN_6f30e9a0()==0 ∨
/// ¬byte[game->[game+0x34]+0x24]&1）→1（隐藏）；否则 0。
/// 输入＝三显式读数（旗位/状态等值/旗位）——单例链与状态链运行期承载。
pub fn g1_hide(unit_flag_0x8000: bool, state_eq1: bool, flag1_set: bool) -> bool {
    if !unit_flag_0x8000 {
        return false; // test je → ret 0
    }
    if !state_eq1 {
        return true; // FUN_6f30e9a0()==0 → ret 1
    }
    !flag1_set // flag1 置→ret 0；否则 ret 1
}

/// g2 死亡位（0x6f671fc0 逐站转录：`[unit+0x5c]>>8&1`）。
pub fn g2_death_bit(unit_0x5c: u32) -> u32 {
    (unit_0x5c >> DEATH_BIT_SHIFT) & 1
}

/// g5 世界帧有效谓词（FUN_6f3597c0 逐站转录）：
/// CGameUI≠0 ∧ [+0x1ac]≠0 ∧ [+0x1b0]≠0 → 1。
pub fn g5_world_frame_ok(cgameui_present: bool, field_1ac: u32, field_1b0: u32) -> bool {
    cgameui_present && field_1ac != 0 && field_1b0 != 0
}

/// FUN_6f30e9a0 语义（尾站 `cmp [ecx+0x610],1; sete al`）——输入为
/// 解析后的 `[ecx+0x610]` 值（链 FUN_6f04efb0(0xd)→[+0x10]→[+8] 运行期承载）。
pub fn state_eq1(value_at_0x610: u32) -> bool {
    value_at_0x610 == 1
}

// ─────────────────────────
// §grid COccupGrid（增补十 C；摘要 occup §D 站级）
// ─────────────────────────

/// 占用格几何/布局常量（FUN_6f3b1630 体）。
pub const GRID_MIN_WIDTH: f32 = 0.03; // [0x6f98636c]
pub const GRID_MIN_WIDTH_VA: u32 = 0x6f98_636c;
pub const GRID_GAP: f32 = 0.002; // [0x6f994e70]
pub const GRID_GAP_VA: u32 = 0x6f99_4e70;
pub const GRID_CELL_HEIGHT: f32 = 0.005; // 0x3ba3d70a 立即数
pub const GRID_CELL_HEIGHT_BITS: u32 = 0x3ba3_d70a;
pub const GRID_CELL_MAX: f32 = 100.0; // 0x42c80000 立即数
pub const GRID_CELL_MAX_BITS: u32 = 0x42c8_0000;
/// 皮肤基名（0x6f98e3bc）与分配源（Ordinal_401(0x138, UI/COccupUI.cpp, 0x3f, 0)）。
pub const GRID_SKIN_BASE: &str = "SimpleHpBarConsoleSmall";
pub const GRID_SKIN_BASE_VA: u32 = 0x6f98_e3bc;
pub const GRID_SOURCE_FILE: &str = "UI/COccupUI.cpp";
pub const GRID_SOURCE_FILE_VA: u32 = 0x6f99_3050;
pub const GRID_ALLOC_SIZE: u32 = 0x138;
pub const GRID_ALLOC_LINE: u32 = 0x3f;
/// 格色双址（FUN_6f0bfa30 出参指针形）。
pub const CELL_LIT_COLOR_ADDR: u32 = super::statusbar::OCCUP_HIGHLIGHT_ADDR; // 0x6fb69bb0
pub const CELL_LIT_COLOR: u32 = super::statusbar::OCCUP_HIGHLIGHT_COLOR; // 0xFFFFF010
pub const CELL_UNLIT_COLOR_ADDR: u32 = 0x6fb6_9bb4;
pub const CELL_UNLIT_COLOR: u32 = 0x4080_8080;
/// TSGrowableArray 头（grid+0x124 起：容量/计数/数组/粒度）。
pub const GRID_ARRAY_CAP_OFF: u32 = 0x124;
pub const GRID_ARRAY_COUNT_OFF: u32 = 0x128;
pub const GRID_ARRAY_DATA_OFF: u32 = 0x12c;
pub const GRID_ARRAY_GRAN_OFF: u32 = 0x130;
/// 格数／上次点亮数／总宽槽。
pub const GRID_CELL_COUNT_OFF: u32 = 0x134;
pub const GRID_LAST_LIT_OFF: u32 = 0x138;
pub const GRID_TOTAL_WIDTH_OFF: u32 = 0x13c;
/// SetLitCount／Resize／ResetAll 体址与 caller 站。
pub const GRID_SET_LIT_VA: u32 = 0x6f3b_1d80;
pub const GRID_RESIZE_VA: u32 = 0x6f3b_1630; // ＝statusbar POOL_GROW_VA 同址（R340 标签精化见消费注记）
pub const GRID_RESET_ALL_VA: u32 = 0x6f38_f5d0;
pub const SET_LIT_CALLER_SITES: [u32; 3] = [0x6f38_3222, 0x6f3a_bbc5, 0x6f3a_da59];
pub const RESIZE_CALLER_SITES: [u32; 3] = [0x6f3a_da66, 0x6f3b_1d93, 0x6f3b_38df];

/// 单个占用格（CSimpleStatusBar 实例的 headless 观察面）。
#[derive(Debug, Clone, PartialEq)]
pub struct GridCell {
    /// `[+0x134]` 有效门（FUN_6f0bc130 绑定后非零＝懒纹理槽）。
    pub texture_bound: bool,
    /// 最近一次 FUN_6f0bfa30 写入的色值（亮黄/回色）。
    pub color: u32,
    /// FUN_6f0bd960 写（宽）。
    pub width: f32,
    /// FUN_6f0bd7c0 写（高）。
    pub height: f32,
    /// vt+0x6c 写（上限 100.0f）。
    pub max_value: f32,
    /// FUN_6f0bd8a0 旗参（首格 0、后续 2）。
    pub anchor_flag: u32,
    /// FUN_6f0bd8a0 x 参（首格 0.0f、后续 0.002f）。
    pub x_offset: f32,
    /// 收缩臂销毁标记（vt+8(1) 后）。
    pub destroyed: bool,
}

impl GridCell {
    /// 新格（分配→ctor→皮肤名→绑定(2) 后：texture_bound=true、余零值）。
    fn new() -> Self {
        GridCell {
            texture_bound: true,
            color: 0,
            width: 0.0,
            height: 0.0,
            max_value: 0.0,
            anchor_flag: 0,
            x_offset: 0.0,
            destroyed: false,
        }
    }
}

/// COccupGrid headless 模型（vt 0x6f992f68·基链 COccupGrid→CSimpleFrame→
/// CLayoutFrame）。字段槽位见各 pub 字段注。
#[derive(Debug, Clone, PartialEq)]
pub struct COccupGrid {
    /// `[+0x12c]` 数组元素（None＝析构/分配失败占位）。
    pub cells: Vec<Option<GridCell>>,
    /// `[+0x124]` 数组容量（TSGrowableArray 首域）。
    pub array_capacity: u32,
    /// `[+0x128]` 数组计数。
    pub array_count: u32,
    /// `[+0x130]` 粒度（0→缺省计算器 FUN_6f38e220·U-5＝[`Self::default_gran`]）。
    pub granularity: u32,
    /// FUN_6f38e220 缺省粒度显式输入（U-5；0＝未供给）。
    pub default_gran: u32,
    /// `[+0x134]` 格数（容量）。
    pub cell_count: u32,
    /// `[+0x138]` 上次点亮数（记账门）。
    pub last_lit: u32,
    /// `[+0x13c]` 总宽（Bind 写入面）。
    pub total_width: f32,
    /// `[+0x60]` 尺度（vt+0x18/0x1c getter 的 fmul 乘数；运行期承载）。
    pub scale: f32,
    /// `[+0x58]` 存宽（FUN_6f0bd960 写）。
    pub width: f32,
    /// `[+0x5c]` 存高（FUN_6f0bd7c0 写）。
    pub height: f32,
}

impl Default for COccupGrid {
    fn default() -> Self {
        // ctor FUN_6f3831a0：基构＋vt 写＋数组头四域清零＋格数/上次清零＋
        // FUN_6f3b1d80(this, 0)（站 0x6f383222——n=0 时记账门早退零效果）。
        COccupGrid {
            cells: Vec::new(),
            array_capacity: 0,
            array_count: 0,
            granularity: 0,
            default_gran: 0,
            cell_count: 0,
            last_lit: 0,
            total_width: 0.0,
            scale: 1.0,
            width: 0.0,
            height: 0.0,
        }
    }
}

impl COccupGrid {
    /// 粒度解析（`[+0x130]`，0→缺省显式输入）。
    fn gran(&self) -> u32 {
        if self.granularity == 0 {
            self.default_gran
        } else {
            self.granularity
        }
    }

    /// FUN_6f3b1d80 三步（`n`＝点亮格数）：
    /// ①`n > [+0x134]` → resize；②`n == [+0x138]` → 早退（零重置零点亮）；
    /// ③FUN_6f38f5d0 全格（0..[+0x134]·活格门）置 0x40808080 → `[+0x138]=n`
    /// → 0..n 逐活格置 0xFFFFF010（FUN_6f0bfa30(cell,&色)）。
    pub fn set_lit_count(&mut self, n: u32) {
        if n > self.cell_count {
            self.resize(n);
        }
        if n == self.last_lit {
            return; // 记账门：早退零重置零点亮
        }
        self.reset_all_cells();
        self.last_lit = n;
        for i in 0..(n as usize).min(self.cells.len()) {
            if let Some(cell) = self.cells[i].as_mut() {
                if cell.texture_bound {
                    cell.color = CELL_LIT_COLOR;
                }
            }
        }
    }

    /// FUN_6f38f5d0 全格回色（0..[+0x134]·`cell[+0x134]` 有效门）。
    pub fn reset_all_cells(&mut self) {
        for i in 0..(self.cell_count as usize).min(self.cells.len()) {
            if let Some(cell) = self.cells[i].as_mut() {
                if cell.texture_bound {
                    cell.color = CELL_UNLIT_COLOR;
                }
            }
        }
    }

    /// FUN_6f3b1630 增容/收缩全形。
    pub fn resize(&mut self, n: u32) {
        let old = self.cell_count;
        if n > old {
            // 增长臂：n > [+0x128] ∧ n > [+0x124] 时数组扩容（粒度向上取整）。
            if n > self.array_count && n > self.array_capacity {
                let gran = self.gran();
                let rounded = if gran != 0 && n % gran != 0 {
                    n + (gran - n % gran)
                } else {
                    n
                };
                self.array_capacity = rounded; // FUN_6f3a8660(esi, rounded)
            }
            self.array_count = n;
            // old..n 逐格：分配（0x138B）→CSimpleStatusBar ctor→皮肤名→绑定(2)。
            for _ in old..n {
                self.cells.push(Some(GridCell::new()));
            }
        } else if n < old {
            // 收缩臂：n..old 逐格 vt+8(1) 销毁＋同构数组臂。
            for i in n..old {
                if let Some(cell) = self.cells[i as usize].as_mut() {
                    cell.destroyed = true;
                }
            }
            if n > self.array_count && n > self.array_capacity {
                let gran = self.gran();
                let rounded = if gran != 0 && n % gran != 0 {
                    n + (gran - n % gran)
                } else {
                    n
                };
                self.array_capacity = rounded;
            }
            self.array_count = n;
        }
        // 公共尾：[+0x134] = n；n ≠ 0 时几何段。
        self.cell_count = n;
        if n == 0 {
            return; // 零格跳过几何（0x6f3b17a9 je）
        }
        // 几何：W = max([+0x13c], 0.03f)（comiss ja 形）；cell_w=(W−(n−1)×0.002f)/n。
        let w = if self.total_width > GRID_MIN_WIDTH {
            self.total_width
        } else {
            GRID_MIN_WIDTH
        };
        self.width = w; // FUN_6f0bd960(grid, W)
        self.height = GRID_CELL_HEIGHT; // FUN_6f0bd7c0(grid, 0.005f)
        let cell_w = (w - (n - 1) as f32 * GRID_GAP) / n as f32;
        for i in 0..(n as usize).min(self.cells.len()) {
            if let Some(cell) = self.cells[i].as_mut() {
                if !cell.destroyed {
                    // FUN_6f0bd8a0：旗 = i==0 ? 0 : 2；x = i==0 ? 0.0f : 0.002f。
                    cell.anchor_flag = if i == 0 { 0 } else { 2 };
                    cell.x_offset = if i == 0 { 0.0 } else { GRID_GAP };
                    cell.width = cell_w; // FUN_6f0bd960(cell, cell_w)
                    cell.height = GRID_CELL_HEIGHT; // FUN_6f0bd7c0(cell, 0.005f)
                    cell.max_value = GRID_CELL_MAX; // vt+0x6c(100.0f)
                }
            }
        }
        // FUN_6f0bd630(grid, 0) 重锚（观察面外——站序注记）。
    }

    /// grid vt+0x18 读数（`fld [+0x60]; fmul [+0x58]`＝缩放×存宽）。
    pub fn scaled_width(&self) -> f32 {
        self.scale * self.width
    }

    /// grid vt+0x1c 读数（`fld [+0x60]; fmul [+0x5c]`＝缩放×存高）。
    pub fn scaled_height(&self) -> f32 {
        self.scale * self.height
    }
}

/// Bind 体 grid 总宽写入式（FUN_6f3b37f0 站 0x6f3b38b1）：
/// `[grid+0x13c] = FUN_6f02a2f0(SelectionCircle, ScaleFactor) × FUN_6f3260b0(unit) × 0.0005f`。
/// `unit_scale`＝FUN_6f3260b0 出参（显式输入·e0223 沿留④对位）。
pub fn bind_grid_total_width(scale_factor: f32, unit_scale: f32) -> f32 {
    scale_factor * unit_scale * super::statusbar::WIDTH_SCALE_COEFF
}

/// Bind 拒绑门：能力码 == 'Advc'（CAbilityDevourCargo·FUN_6f5c5e20）即拒。
pub fn bind_reject_advc(ability_code: u32) -> bool {
    ability_code == ADVC_KEY
}

// ─────────────────────────
// §slot28 每帧刷新（增补八 B／增补十 C；摘要 occup §D 站级）
// ─────────────────────────

/// 钳制常数（slot28 显支；位型由套件从 Game.dll 直读对拍）。
pub const CLAMP_HALF: f32 = 0.5; // [0x6f950d88]（EV58/R374 同址 join）
pub const CLAMP_HALF_VA: u32 = 0x6f95_0d88;
pub const CLAMP_PAD: f32 = 0.0425; // [0x6f994ea8]
pub const CLAMP_PAD_VA: u32 = 0x6f99_4ea8;
pub const CLAMP_EPS: f32 = 0.004; // [0x6f994e78]
pub const CLAMP_EPS_VA: u32 = 0x6f99_4e78;
/// 锚定/重锚 setter 与 CTextArea 取矩形体。
pub const ANCHOR_SET_VA: u32 = 0x6f0b_d830;
pub const REANCHOR_VA: u32 = 0x6f0b_d630;
pub const GET_RECT_VA: u32 = 0x6f0b_ce10;
/// FUN_6f0bd960/FUN_6f0bd7c0（槽 +0x58/+0x5c setter 对偶·EV59）。
pub const SET_WIDTH_VA: u32 = 0x6f0b_d960;
pub const SET_HEIGHT_VA: u32 = 0x6f0b_d7c0;

/// slot28 六门显式入参（体未全闭或运行期链承载＝入参；任务书令谓词入参不猜）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slot28Gates {
    /// g1＝FUN_6f635190(unit) 返回值（≠0 → 隐藏支）。
    pub g1: bool,
    /// g2＝unit vt+0x13c 返回值（≠0 → 死亡）。
    pub g2: bool,
    /// g3＝byte[unit+0x20]&1（≠0 → IsUnitHidden）。
    pub g3: bool,
    /// g4＝unit vt+0x100(0,4) 返回值（==0 → 不可见）。
    pub g4: bool,
    /// g5＝FUN_6f3597c0 返回值（==0 → 世界帧无效）。
    pub g5: bool,
    /// g6＝FUN_6f358cf0 成功出参（edx 8B 出参双 float；None＝返 0 → 隐藏）。
    pub g6: Option<(f32, f32)>,
}

/// slot28 锚定输出（FUN_6f0bd830 站参序：arg2/arg3——轴名中性·U-1）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slot28Anchor {
    /// FUN_6f0bd830 arg2＝clamp(out_xy[0], [n, m])。
    pub arg2: f32,
    /// FUN_6f0bd830 arg3＝clamp(out_xy[1], [u, a]) − 0.004f。
    pub arg3: f32,
}

/// slot28 出口（站序对应）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Slot28Outcome {
    /// 尾 B（0x6f3abdc8）：绑定引用零／TRef 解析零／'lga+' 败／活性门败 → 解绑。
    UnbindTailB,
    /// 尾 A（0x6f3abdba）：'Acar' 零／FUN_6f037810 零 → 解绑。
    UnbindTailA,
    /// 0x6f3abda2：`[+0x90]=0`＋vt+0x64 隐。
    Hidden,
    /// 0x6f3abd8e：锚定＋`[+0x90]=1`＋vt+0x68 显。
    Shown(Slot28Anchor),
}

/// slot28 刷新总出口（出站序＋抄宽段读数）。
#[derive(Debug, Clone, PartialEq)]
pub struct Slot28Result {
    pub outcome: Slot28Outcome,
    /// grid vt+0x18/vt+0x1c 读数（缩放×存宽/存高）＝FUN_6f0bd960/6f0bd7c0
    /// 抄给 COccupUI 自身的值。None＝未达抄宽段（尾 A/B 早退——抄宽站在
    /// 装载站之后·引擎序 0x6f3abbc5→0x6f3abbca）。
    pub grid_screen: Option<(f32, f32)>,
}

/// slot28 每帧刷新输入（引擎域逐段映射；`grid` 恒非空——ctor 0x140B 建
/// 子管理器，[+0x128]==0 时 vt+0x18 间接即崩＝运行期不变式）。
pub struct Slot28Frame<'g> {
    /// `[+0x124]` 绑定引用容器是否为零。
    pub bind_ref_present: bool,
    /// FUN_6f037350([edi+0xc],[edi+0x10]) 解析出的 Agile 对象 tag（None＝零）。
    pub resolved_tag: Option<u32>,
    /// 活性门 `[ecx+0x20]==0`（true＝活性过）。
    pub active: bool,
    /// FUN_6f46f440(edi,'Acar') 结果（false＝零 → 尾 A）。
    pub acar_present: bool,
    /// FUN_6f037810(ebx) 结果（false＝零 → 尾 A）。
    pub acar_live: bool,
    /// 'Acar' 实例 `[+0x74]`（已占空间——装载站 0x6f3abbc5 入参）。
    pub occupied: u32,
    /// 子管理器（恒引用；`grid_present` 只门 FUN_6f3b1d80 调用站）。
    pub grid: &'g mut COccupGrid,
    /// `[+0x128]` 非零门（station 0x6f3abbc0 je 只跳过 SetLitCount）。
    pub grid_present: bool,
    /// 六门。
    pub gates: Slot28Gates,
    /// wf+0xb4 CTextArea 取矩形（None＝[+0x54]==0 返 0——零矩形承载；
    /// slot28 不查返回值）。
    pub wf_rect: Option<[f32; 4]>,
    /// 自身 vt+0x18（缩放×[+0x58]＝宽）。
    pub scaled_width: f32,
    /// 自身 vt+0x1c（缩放×[+0x5c]＝高）。
    pub scaled_height: f32,
}

/// slot28 显支钳制数学（站 0x6f3abc70..0x6f3abd7c 逐站转录·comiss 语义）：
/// - `a = max(rect[2]−s_h, rect[0])`（comiss rect0,(rect2−h)；jbe 保 rhs）
/// - `u = min(rect[0]+s_h+0.0425f, a)`（comiss cand,a；jbe 保 cand）
/// - `m = max(rect[3]−w/2, rect[1])`、`n = min(rect[1]+w/2, m)`（同 a/u 形）
/// - `f10 = clamp(out_xy[1], [u, a])`（先 min 后 max·comiss 语义）
/// - `px = clamp(out_xy[0], [n, m])`
/// - FUN_6f0bd830(1, px, f10−0.004f, 1)
///
/// rect[0]/rect[2] 与自身高尺度积配对、rect[1]/rect[3] 与宽半积配对
/// （轴名未解码·U-1）；NaN 沿 comiss 无序→jbe 方向传播（与 Rust
/// `f32::max` 语义异——测试向量锁定）。
pub fn slot28_anchor_math(
    out_xy: (f32, f32),
    rect: [f32; 4],
    scaled_width: f32,
    scaled_height: f32,
) -> Slot28Anchor {
    let hw = scaled_width * CLAMP_HALF;
    // a：站 0x6f3abcaf..d7（xmm4=rect[2]−h；comiss rect[0],xmm4；jbe 保 xmm4）。
    let a_rhs = rect[2] - scaled_height;
    let a = if !(rect[0] > a_rhs) { a_rhs } else { rect[0] };
    // u：站 0x6f3abcd3(+s_h)＋0x6f3abddc(+0.0425f)＋comiss xmm0,xmm4；jbe 保 xmm0。
    let u_cand = rect[0] + scaled_height + CLAMP_PAD;
    let u = if !(u_cand > a) { u_cand } else { a };
    // m：站 0x6f3abcec..d10（xmm2=rect[3]−hw；comiss rect[1],xmm2；jbe 保 xmm2）。
    let m_cand = rect[3] - hw;
    let m = if !(rect[1] > m_cand) { m_cand } else { rect[1] };
    // n：站 0x6f3abd0c..25（xmm1=rect[1]+hw；comiss xmm1,xmm2；jbe 保 xmm1）。
    let n_cand = rect[1] + hw;
    let n = if !(n_cand > m) { n_cand } else { m };
    // f10：站 0x6f3abd1d..3c——先 comiss a,f10（ja 保 f10）后 comiss f10,u（ja 保 f10）。
    let mut f10 = out_xy.1;
    if !(a > f10) {
        f10 = a;
    }
    if !(f10 > u) {
        f10 = u;
    }
    // px：站 0x6f3abd41..5b——先 comiss m,px（ja 保 px）后 comiss px,n（ja 保 px）。
    let mut px = out_xy.0;
    if !(m > px) {
        px = m;
    }
    if !(px > n) {
        px = n;
    }
    Slot28Anchor {
        arg2: px,
        arg3: f10 - CLAMP_EPS,
    }
}

/// slot28 每帧刷新纯核（FUN_6f3abb40 逐站流）。
pub fn slot28_refresh(f: Slot28Frame<'_>) -> Slot28Result {
    // 尾 B 支（绑定引用解析段）——抄宽站未达。
    if !f.bind_ref_present {
        return Slot28Result {
            outcome: Slot28Outcome::UnbindTailB, // 0x6f3abb52 je
            grid_screen: None,
        };
    }
    match f.resolved_tag {
        None => {
            return Slot28Result {
                outcome: Slot28Outcome::UnbindTailB, // 0x6f3abb65 je
                grid_screen: None,
            };
        }
        Some(tag) => {
            if tag != LGA_TAG {
                return Slot28Result {
                    outcome: Slot28Outcome::UnbindTailB, // cmove 门零 → 0x6f3abb79 je
                    grid_screen: None,
                };
            }
        }
    }
    if !f.active {
        return Slot28Result {
            outcome: Slot28Outcome::UnbindTailB, // 0x6f3abb83 jne
            grid_screen: None,
        };
    }
    // 尾 A 支（'Acar' 检索段）——抄宽站未达。
    if !f.acar_present {
        return Slot28Result {
            outcome: Slot28Outcome::UnbindTailA, // 0x6f3abba3 je
            grid_screen: None,
        };
    }
    if !f.acar_live {
        return Slot28Result {
            outcome: Slot28Outcome::UnbindTailA, // 0x6f3abbb2 je
            grid_screen: None,
        };
    }
    // 子管理器装载（站 0x6f3abbc0 je 只门 SetLitCount 调用）。
    if f.grid_present {
        f.grid.set_lit_count(f.occupied);
    }
    // grid vt+0x18/vt+0x1c → FUN_6f0bd960/FUN_6f0bd7c0 抄自身（装载后读——
    // resize 若变几何，读数为新值）。
    let grid_screen = Some((f.grid.scaled_width(), f.grid.scaled_height()));
    // 六门（任一败 → 隐支 0x6f3abda2）。
    let g = f.gates;
    if g.g1 || g.g2 || g.g3 || !g.g4 || !g.g5 {
        return Slot28Result {
            outcome: Slot28Outcome::Hidden,
            grid_screen,
        };
    }
    let Some((p0, p1)) = g.g6 else {
        return Slot28Result {
            outcome: Slot28Outcome::Hidden, // g6 返 0 → 0x6f3abda2
            grid_screen,
        };
    };
    // 显支：wf 取矩形（None＝零矩形）＋钳制数学＋锚定。
    let rect = f.wf_rect.unwrap_or([0.0; 4]);
    let anchor = slot28_anchor_math((p0, p1), rect, f.scaled_width, f.scaled_height);
    Slot28Result {
        outcome: Slot28Outcome::Shown(anchor),
        grid_screen,
    }
}

// ─────────────────────────
// §cargo 载货实例域（增补九 A／增补十 A；摘要 occup §C/§B2/§D3）
// ─────────────────────────

/// 载货实例槽位常量（CAbility 载货能力实例·十类 slot 共享体网络）。
pub const CARGO_FLAGS_OFF: u32 = 0x20;
pub const CARGO_HOST_OFF: u32 = 0x30;
pub const CARGO_DATA_FIELD_OFF: u32 = 0x50;
pub const CARGO_USED_OFF: u32 = 0x74;
pub const CARGO_TOTAL_OFF: u32 = 0x7c;
pub const CARGO_SLOT_BASE_OFF: u32 = 0x84;
pub const CARGO_SLOT_STRIDE: u32 = 0xc;
pub const CARGO_SLOT_COUNT: usize = 10;
pub const CARGO_COUNT_BASE_OFF: u32 = 0x224;
pub const CARGO_FLAG10_BASE_OFF: u32 = 0x250;
/// CAgentTimer 两槽（计时域沿留照录——零建模）。
pub const CARGO_TIMER_A_OFF: u32 = 0x278;
pub const CARGO_TIMER_B_OFF: u32 = 0x28c;
/// 计时键（标签形——node+0x1c·E-0231 域）。
pub const CARGO_TIMER_KEY: u32 = 0xd01c1;
/// +0x20 旗位（字节面）。
pub const CARGO_FLAG_UNLOADING: u32 = 0x200;
pub const CARGO_FLAG_ORDERBAND: u32 = 0x400;
pub const CARGO_FLAG_TICK_TRANSIENT: u32 = 0x800;
/// 槽旗 bit4（值 4——落点规则与 f480 置位）。
pub const SLOT_FLAG_BIT4: u32 = 4;
/// 宿主订单头槽（[host+0x19c] 句柄对）与订单 id 槽（条目[+0x24]）。
pub const HOST_ORDER_HEAD_OFF: u32 = 0x19c;
pub const ORDER_ENTRY_ID_OFF: u32 = 0x24;
/// CUnit vt+0xb8 位置对（返 &unit+0x164；FUN_6f03b720 12B 清零+填充）。
pub const UNIT_POS_PAIR_OFF: u32 = 0x164;
pub const HOST_POS_GETTER_VT_SLOT: u32 = 0xb8;
pub const HOST_POS_FILL_VA: u32 = 0x6f03_b720;
/// Adro 目标点槽（SimpleSpell 对：vt+0x3cc→[+0xf8]／vt+0x3d0→[+0x100]；
/// getter 返 out 指针·调用方解引）。
pub const ADRO_TARGET_X_OFF: u32 = 0xf8;
pub const ADRO_TARGET_Y_OFF: u32 = 0x100;
pub const ADRO_TARGET_GETTER_X_VT_SLOT: u32 = 0x3cc;
pub const ADRO_TARGET_GETTER_Y_VT_SLOT: u32 = 0x3d0;
/// 'Bply' 能力运输尺寸槽。
pub const BPLY_SIZE_OFF: u32 = 0xe8;
pub const BPLY_SIZE_GETTER_VT_SLOT: u32 = 0x370;
/// 每载卸放发射体（R113 增补十四已档全形——调用语境引用）。
pub const EMITTER_VA: u32 = 0x6f57_0190;

/// 载货槽（0xc 内观察面：句柄对 +0x0/+0x4；+0x8 体未读站）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CargoSlot {
    /// `[slot+0]` 句柄对首。
    pub h0: u32,
    /// `[slot+4]` 句柄对次。
    pub h1: u32,
}

impl CargoSlot {
    /// pair 有效性门：`[slot+4] & [slot] != 0xffffffff`。
    pub fn pair_valid(&self) -> bool {
        self.h1 & self.h0 != 0xffff_ffff
    }
    /// 空槽形（装载失败臂 `-1/-1`）。
    pub const EMPTY: CargoSlot = CargoSlot {
        h0: 0xffff_ffff,
        h1: 0xffff_ffff,
    };
}

/// CAbility 载货实例 headless 模型（fba0/f480 this 面＋feb0 落点规则）。
#[derive(Debug, Clone, PartialEq)]
pub struct CargoInstance {
    /// `[+0x30]` host（零时调用方走 FUN_6f038ae0 兜底——显式输入）。
    pub host: u32,
    /// `[+0x20]` 旗。
    pub flags: u32,
    /// `[+0x50]` 数据字段号（未定谳·U-4——显式输入承载）。
    pub data_field: u32,
    /// `[+0x74]` 已占空间（写站谱：ctor 清零/装载 add/卸货 sub）。
    pub used_space: i32,
    /// `[+0x7c]` 计数。
    pub total: u32,
    /// `[+0x84]` 起十×0xc 槽。
    pub slots: [CargoSlot; CARGO_SLOT_COUNT],
    /// `[+0x224]` 起十计数。
    pub counts: [u32; CARGO_SLOT_COUNT],
    /// `[+0x250]` 起十旗。
    pub flags10: [u32; CARGO_SLOT_COUNT],
    /// `[+0x278]`/`[+0x28c]` CAgentTimer 布防态（计时域沿留——只记旗）。
    pub timer_a_armed: bool,
    pub timer_b_armed: bool,
}

impl Default for CargoInstance {
    fn default() -> Self {
        CargoInstance {
            host: 0,
            flags: 0,
            data_field: 0,
            used_space: 0,
            total: 0,
            slots: [CargoSlot::EMPTY; CARGO_SLOT_COUNT],
            counts: [0; CARGO_SLOT_COUNT],
            flags10: [0; CARGO_SLOT_COUNT],
            timer_a_armed: false,
            timer_b_armed: false,
        }
    }
}

impl CargoInstance {
    /// 空计数早退臂谓词（fba0 头站）。
    pub fn is_empty(&self) -> bool {
        self.total == 0
    }
}

/// 载货实例解析器替身（FUN_6f044150 句柄对→记录；E-0250e 在档语义；
/// None＝返 0）。
pub type Resolver<'r> = dyn Fn(&CargoSlot) -> Option<u32> + 'r;

/// 订单带落点规则出口（feb0 中段；站 0x6f56ff19..0x6f56ff98）。
#[derive(Debug, Clone, PartialEq)]
pub enum DropTarget {
    /// arg2 句柄对直通（[ebp-0x14]=arg2[0]/[ebp-0x10]=arg2[4]）。
    Pair(u32, u32),
    /// Adro≠0 ∧ order_match ∧ !(槽旗&4) → Adro 目标点（[+0xf8]/[+0x100]）。
    AdroPoint(f32, f32),
    /// 回退 host 位置对（vt+0xb8=&unit+0x164 → FUN_6f03b720 out[0]/out[1]）。
    HostPosition(f32, f32),
}

/// 订单带（feb0）可观察出口（本刀承载面：落点规则＋[+0x74] 减站＋隐桩门；
/// 发射臂/arg3 阈值支＝U-7 调用语境已档不建模）。
#[derive(Debug, Clone, PartialEq)]
pub struct BandDrop {
    /// edx＝宿主当前订单 == Adro 订单 id（0xd0050）。
    pub order_match: bool,
    /// 落点（对/点/宿主位）。
    pub target: DropTarget,
    /// 减站前的 `[+0x74]`（空旗 sete 站 0x6f56ff9d 读数）。
    pub used_before: i32,
    /// 减站后的 `[+0x74]`（`sub [+0x74], size`·站 0x6f570063）。
    pub used_after: i32,
    /// 隐桩门（空前置∧现零→FUN_6f5873c0·站 0x6f570168）。
    pub unbind_triggered: bool,
}

/// 订单带落点规则纯核（feb0 站 0x6f56ff19..0x6f56ff98 逐站转录）。
/// 输入：`arg2_pair`＝feb0 arg2（可选句柄对指针）；`slot_flag`＝
/// `[this+i*4+0x250]`；`adro_present`＝FUN_6f46f440(host,'Adro')≠0；
/// `order_id_at_24`＝宿主首订单条目 `[+0x24]`（None＝句柄对无效或解析零）；
/// `adro_target`＝(Adro[+0xf8], Adro[+0x100])；`host_pos`＝(host[+0x164],
/// host[+0x168])。
pub fn drop_point(
    arg2_pair: Option<(u32, u32)>,
    slot_flag: u32,
    adro_present: bool,
    order_id_at_24: Option<u32>,
    adro_target: (f32, f32),
    host_pos: (f32, f32),
) -> (bool, DropTarget) {
    // edx=1 ⇔ 宿主首订单条目可解析 ∧ Adro≠0 ∧ 条目[+0x24]==Adro->vt+0x348()
    // （＝0xd0050·FUN_6f589260）。
    let order_match = order_id_at_24
        .map(|id| adro_present && id == ADRO_ORDER_ID)
        .unwrap_or(false);
    // arg2≠0：句柄对直通进落点对（跳过选择段）。
    if let Some((h0, h1)) = arg2_pair {
        return (order_match, DropTarget::Pair(h0, h1));
    }
    // arg2==0 ∧ Adro≠0 ∧ edx ∧ !(旗&4) → Adro 点；否则 host 位置对。
    if adro_present && order_match && slot_flag & SLOT_FLAG_BIT4 == 0 {
        (
            order_match,
            DropTarget::AdroPoint(adro_target.0, adro_target.1),
        )
    } else {
        (
            order_match,
            DropTarget::HostPosition(host_pos.0, host_pos.1),
        )
    }
}

/// 订单带承载（feb0 本刀段；`cargo_size`＝FUN_6f46fbf0(cargo,1) 出参）。
pub fn order_band(
    inst: &mut CargoInstance,
    slot: usize,
    arg2_pair: Option<(u32, u32)>,
    adro_present: bool,
    order_id_at_24: Option<u32>,
    adro_target: (f32, f32),
    host_pos: (f32, f32),
    cargo_size: i32,
) -> BandDrop {
    let slot_flag = inst.flags10[slot];
    let (order_match, target) = drop_point(
        arg2_pair,
        slot_flag,
        adro_present,
        order_id_at_24,
        adro_target,
        host_pos,
    );
    let used_before = inst.used_space;
    inst.used_space -= cargo_size; // 站 0x6f570063 `sub [edi+0x74], size`
    let used_after = inst.used_space;
    // 隐桩门：空前置（sete 站）∧ 现零 → FUN_6f5873c0。
    let unbind_triggered = used_before == 0 && used_after == 0;
    BandDrop {
        order_match,
        target,
        used_before,
        used_after,
        unbind_triggered,
    }
}

/// drop_one（FUN_6f56fba0 逐站转录；`resolver`＝FUN_6f044150 替身；
/// `band`＝feb0 承载闭包（归零槽时以 (inst, slot, 透传对) 调用——
/// feb0 其余入参由闭包捕获）。
pub fn drop_one(
    inst: &mut CargoInstance,
    fwd_pair: Option<(u32, u32)>,
    resolver: &Resolver<'_>,
    mut band: impl FnMut(&mut CargoInstance, usize, Option<(u32, u32)>) -> BandDrop,
) -> DropOneOutcome {
    if inst.total == 0 {
        inst.flags &= !CARGO_FLAG_UNLOADING; // 早退臂 [+0x20] &= ~0x200
        return DropOneOutcome::EmptyClearedFlag;
    }
    let mut found: Option<usize> = None;
    for i in 0..CARGO_SLOT_COUNT {
        let slot = inst.slots[i];
        if !slot.pair_valid() {
            continue; // 0x6f56fbea je
        }
        if resolver(&slot).unwrap_or(0) == 0 {
            continue; // 0x6f56fbf8 je（rec==0——None 即 0）
        }
        if inst.counts[i] == 0 {
            continue; // 0x6f56fbfe je
        }
        inst.counts[i] -= 1; // dec
        if inst.counts[i] != 0 {
            continue; // jne → 继续扫描
        }
        found = Some(i); // 归零槽记录＋break
        break;
    }
    let Some(i) = found else {
        return DropOneOutcome::NoSlotZeroed; // 0x6f56fc2d je → 直退（零订单带调用）
    };
    // FUN_6f56feb0(this, i, arg1→arg2 位, arg2→arg3 位)——透传对面见 C10。
    let band_out = band(inst, i, fwd_pair);
    inst.flags10[i] = 0;
    inst.counts[i] = 0;
    inst.total -= 1;
    inst.timer_a_armed = false; // FUN_6f0434f0(+0x278) 撤旧（计时域沿留）
    if inst.total == 0 {
        return DropOneOutcome::Dropped {
            slot: i,
            band: band_out,
            finished: true, // FUN_6f573780
            rearmed: false,
        };
    }
    DropOneOutcome::Dropped {
        slot: i,
        band: band_out,
        finished: false,
        rearmed: true, // FUN_6f3f78b0(+0x50)＋FUN_6f043700(0xd01c1)（timer_b 布防）
    }
}

/// drop_one 出口。
#[derive(Debug, Clone, PartialEq)]
pub enum DropOneOutcome {
    /// `[+0x7c]==0` 早退：`[+0x20] &= ~0x200`（已应用于实例）。
    EmptyClearedFlag,
    /// 扫描毕无归零槽——直退（零订单带调用；扫描途中所过有效槽计数已递减）。
    NoSlotZeroed,
    /// 归零槽 i：订单带＋清槽＋计数/撤防/重布防。
    Dropped {
        slot: usize,
        /// 订单带落点（feb0 语义·见 [`drop_point`]）。
        band: BandDrop,
        /// `[+0x7c]==0` → FUN_6f573780（终局支）。
        finished: bool,
        /// 否则 FUN_6f3f78b0(+0x50)＋FUN_6f043700(0xd01c1)（布防·计时域沿留）。
        rearmed: bool,
    },
}

/// drop_for（FUN_6f570480 逐站转录；`target`＝arg1 记录 id）。
/// 返回＝Some((命中槽, 订单带出口, 终局支))；None＝遍尽回 0。
/// 怪癖照录：pair 无效→解析 0 参与比对＝target==0 可命中空槽。
pub fn drop_for(
    inst: &mut CargoInstance,
    target: u32,
    resolver: &Resolver<'_>,
    mut band: impl FnMut(&mut CargoInstance, usize, Option<(u32, u32)>) -> BandDrop,
) -> Option<(usize, BandDrop, bool)> {
    let mut found: Option<usize> = None;
    for i in 0..CARGO_SLOT_COUNT {
        let slot = inst.slots[i];
        // 0x6f570490..a5：pair 有效→FUN_6f044150；无效→eax=0——两路统一与
        // arg1 比对（＝target==0 可命中空槽的字节级怪癖）。
        let rec_val = if slot.pair_valid() {
            resolver(&slot).unwrap_or(0)
        } else {
            0
        };
        if rec_val == target {
            found = Some(i);
            break;
        }
    }
    let Some(i) = found else {
        return None; // 遍尽回 0
    };
    let orig = inst.counts[i];
    inst.flags10[i] |= SLOT_FLAG_BIT4; // 旗 |= 4
    let band_out = band(inst, i, None); // FUN_6f56feb0(this,i,0,0)
    if orig == 0 {
        // orig≤0（jle 0x6f570597）：保 |4 旗·不清槽·不紧缩。
        return Some((i, band_out, false));
    }
    inst.flags10[i] = 0;
    inst.counts[i] = 0;
    inst.total -= 1;
    // 十计数紧缩：0x224..0x248 全十项 >orig 逐一递减（自身项已清零恒不触发）。
    for c in inst.counts.iter_mut() {
        if *c > orig {
            *c -= 1;
        }
    }
    let finished = inst.total == 0; // ==0 → FUN_6f573780（终局支）
    Some((i, band_out, finished))
}

/// 单位运输尺寸（FUN_6f46fbf0 逐站转录）：
/// arg1≠0 ∧ 'Bply' 实例≠0 ∧ vt+0x370()≠0 → `[abi+0xe8]`；
/// 否则 FUN_6f652a40([unit+0x30])≠0 → 其值，0 → −1。
/// 输入：`arg1`＝栈参（调用方恒传 1）；`bply_size`＝'Bply' 支结果
/// （None＝检索零或 vt+0x370 为 0）；`unit_data`＝缺省支读数。
pub fn cargo_size_of_unit(arg1: u32, bply_size: Option<u32>, unit_data: u32) -> i32 {
    if arg1 != 0 {
        if let Some(sz) = bply_size {
            return sz as i32;
        }
    }
    if unit_data != 0 {
        unit_data as i32
    } else {
        -1
    }
}

/// slot16 显示触发（FUN_6f5899f0 站 0x6f589a1c..0x6f589a2a）：
/// trunc(容量)≠0 ∧ `[+0x74]`≠0 → FUN_6f67c6a0(host, 1)。
pub fn occupancy_show_gate(capacity: u32, used: i32) -> bool {
    capacity != 0 && used != 0
}

/// 装载体显示桩（FUN_6f582330 尾 0x6f5823c7..0x6f5823d5）：
/// 空前置 ∧ 现非零 → 显桩 FUN_6f588f70（站 0x6f5824f8 add 后）。
pub fn load_show_trigger(was_empty: bool, used_now: i32) -> bool {
    was_empty && used_now != 0
}

/// tick 体分派（FUN_6f57e100 头站；0x200 置位→drop_one 臂，否则起卸臂）。
pub fn tick_dispatch(inst_flags: u32) -> bool {
    inst_flags & CARGO_FLAG_UNLOADING != 0
}

/// 货运接收端分派臂（FUN_6f587460 链式减法·slot3 五货运共享）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnEventArm {
    /// 0xd01a0 → vt+0x30c（slot195 FUN_6f57dac0 死亡解绑）。
    Slot195,
    /// 0xd004f → 直调 FUN_6f589550（非槽）。
    DirectUnload,
    /// 0xd0144 → 返 1。
    Return1,
    /// 0xd01a2 → vt+0x310（slot196）。
    Slot196,
    /// 0xd01c1 → vt+0x314（slot197 tick）。
    Slot197,
    /// 余 → 返 0。
    None,
}

/// 货运接收端分派（FUN_6f587460 逐站转录）。
pub fn on_event_dispatch(id: u32) -> OnEventArm {
    if id == 0xd01a0 {
        return OnEventArm::Slot195;
    }
    if id == 0xd004f {
        return OnEventArm::DirectUnload;
    }
    if id == 0xd0144 {
        return OnEventArm::Return1;
    }
    if id == 0xd01a2 {
        return OnEventArm::Slot196;
    }
    if id == 0xd01c1 {
        return OnEventArm::Slot197;
    }
    OnEventArm::None
}
