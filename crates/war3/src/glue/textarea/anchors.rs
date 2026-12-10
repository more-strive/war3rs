//! `CTextArea` 静态锚（E-0325 增补三）：VA 锚／运行期与定义侧字段偏移／apply[24] 位门／
//! ctor 与几何常量。证据契约与未决见 [`super`] 档头；本文件只放常量与位表，零行为。

// ─────────────────────────
// 一、VA 锚
// ─────────────────────────

/// `CTextArea` ctor `FUN_6f0b56e0`（`ret 0xc`；真体域内 25 条指令逐字节对位）。
pub const CTOR_FN: u32 = 0x6f0b_56e0;
/// 追加 `FUN_6f0b5a40(new)`（`ret 4`）。
pub const APPEND_FN: u32 = 0x6f0b_5a40;
/// 清空／重建行 `FUN_6f0b5b10`（`FUN_6f0b6500` 首站「清空」；MaxLines 落地后站「重建行」）。
pub const RESET_ROWS_FN: u32 = 0x6f0b_5b10;
/// 清空＋追加（SetText 形）`FUN_6f0b6500(s)`（`ret 4`）。
pub const SET_TEXT_FN: u32 = 0x6f0b_6500;
/// 行框几何 `FUN_6f0b5c90`（真体域 `[0x6f0b5c90, 0x6f0b5ff5)`）。
pub const LAYOUT_ROWS_FN: u32 = 0x6f0b_5c90;
/// 行解析 `FUN_6f0b6520`。
pub const PARSE_LINES_FN: u32 = 0x6f0b_6520;
/// MaxLines 落地 `FUN_6f0b64d0(maxLines)`（`ret 4`）。
pub const SET_MAX_LINES_FN: u32 = 0x6f0b_64d0;
/// 帧更新体 `FUN_6f0b6120`（增补四事实③：`+0x224≠0`→行构建；`+0x228≠0`→行解析；
/// `+0x220≠0`→滚到底/填行；尾基座 `FUN_6f0a3680`——三体直调站各恰 1）。
pub const FRAME_UPDATE_FN: u32 = 0x6f0b_6120;
/// 滚到底/填行体 `FUN_6f0b6180`（增补四事实⑤；入口清 `+0x220`）。
pub const SCROLL_FILL_FN: u32 = 0x6f0b_6180;
/// 首逻辑行 `FUN_6f0b5c50`（隐藏→0／显示→`(int)上限−(int)位`）。
pub const FIRST_ROW_FN: u32 = 0x6f0b_5c50;
/// 环下标映射 `FUN_6f0b5c10`（`MaxLines≠0 ∧ 数≥MaxLines → 写位＋逻辑行（≥数减一次）`）。
pub const RING_INDEX_FN: u32 = 0x6f0b_5c10;
/// 行框填串 `FUN_6f0aa130(行框, 行串)`。
pub const ROW_SET_TEXT_FN: u32 = 0x6f0a_a130;
/// SetPosition `FUN_6f0ab3b0(滚动条, 值, 通知)`：钳 `[下限 +0x1ec, 上限 +0x1f0]` 写位
/// `+0x1f4`→`vt+0x108`（滑块定位体 `FUN_6f0ab550`）→通知非零再 `FUN_6f0ab060`。
pub const SCROLL_SET_POSITION_FN: u32 = 0x6f0a_b3b0;
/// 失效环插环体 `FUN_6f0bd630`（增补四事实③：`param≠0` 先虚调槽 1 试求值、成功即返；
/// 否则摘出重插环首 `0x6fb6641c`——待重算标记集合）。
pub const LAYOUT_RING_INSERT_FN: u32 = 0x6f0b_d630;
/// 环泵 `FUN_6f0bd6b0→FUN_6f0bd280`（环尾待重算布局逐个求值）。
pub const LAYOUT_RING_PUMP_FN: u32 = 0x6f0b_d6b0;
/// 宽因子 setter `FUN_6f0bd960`（写 `+0x58`；E-0169/E-0331 C2′ ＋增补四 E-static）。
pub const SET_WIDTH_FN: u32 = 0x6f0b_d960;
/// 高因子 setter `FUN_6f0bd7c0`（写 `+0x5c`；同上）。
pub const SET_HEIGHT_FN: u32 = 0x6f0b_d7c0;
/// 尺度 setter `FUN_6f0bd7e0`（`|Δ|≥2^-22` 才清 `+0x54`、写 `+0x60`；增补四勘误候选 2）。
pub const SET_SCALE_FN: u32 = 0x6f0b_d7e0;
/// 行构建体 `FUN_6f0b5c90` 的 E8 直调站（恰 1＝帧更新体 `FUN_6f0b6120` 站 `0x6f0b612f`）。
pub const LAYOUT_ROWS_CALL_SITE: u32 = 0x6f0b_612f;
/// 影像素位移取整原语（E-0217／增补四事实②：`FUN_6f0d0380`＝x 轴 `trunc(v+±0.5)`、
/// `FUN_6f0d0310`＝y 轴；无上下文支 `v=f32(d×视口宽/高)`）。
pub const ROW_SHADOW_DISPL_X_FN: u32 = 0x6f0d_0380;
pub const ROW_SHADOW_DISPL_Y_FN: u32 = 0x6f0d_0310;
/// apply[24] `FUN_6f094840(def, runtime)`。
pub const APPLY24_FN: u32 = 0x6f09_4840;
/// 定义侧写回 `FUN_6f08d350`（TEXTAREA 定义写回体）。
pub const DEF_WRITEBACK_FN: u32 = 0x6f08_d350;
/// 取矩形 `FUN_6f0bce10`（子对象虚表槽 4；`+0x54` 有效性门，`+0x44..+0x53` 四浮点）。
pub const RECT_GET_FN: u32 = 0x6f0b_ce10;
/// 子对象虚表槽 6（取高度）——行构建以 `vt+0x18` 调用，摘要记「滚动子尺寸」。
pub const SUB_VT6_FN: u32 = 0x6f0a_3320;
/// 主虚表／子对象虚表。
pub const VT_MAIN: u32 = 0x6f95_c610;
pub const VT_SUB: u32 = 0x6f95_c724;
/// 字体广播槽落点（主虚表槽 31/32：SetFont／SetFontHeight 尾调）。
pub const NOTIFY_FONT_CHANGED_BODY: u32 = 0x6f09_b8b0;
pub const NOTIFY_SIZE_CHANGED_BODY: u32 = 0x6f09_b8e0;
/// 行框基类创建包装（`CTextFrame.cpp:0x1bc`，E-0168 事实⑤）。
pub const ROW_FRAME_CREATE_FN: u32 = 0x6f0a_9560;
/// 影色站（E-0275④：`FUN_6f0a9390(帧, ARGB, &位移对)`）。
pub const ROW_SHADOW_SETTER_FN: u32 = 0x6f0a_9390;

// ─────────────────────────
// 二、字段偏移（运行期 `+0xNN`／定义侧 `def+0xNN`）
// ─────────────────────────

/// 字体柄 `+0x30`／字号 `+0x34`。
pub const OFF_FONT_HANDLE: u32 = 0x30;
pub const OFF_FONT_SIZE: u32 = 0x34;
/// 行串容器 `{容 +0x1e4, 数 +0x1e8, 数据 +0x1ec, 步长 +0x1f0}`。
pub const OFF_LINE_CAP: u32 = 0x1e4;
pub const OFF_LINE_COUNT: u32 = 0x1e8;
pub const OFF_LINE_DATA: u32 = 0x1ec;
pub const OFF_LINE_STRIDE: u32 = 0x1f0;
/// 行串环形写位 `+0x1f4`。
pub const OFF_RING_WRITE_POS: u32 = 0x1f4;
/// MaxLines `+0x1f8`。
pub const OFF_MAX_LINES: u32 = 0x1f8;
/// 行框容器 `{容 +0x1fc, 数 +0x200, 数据 +0x204, 步长 +0x208}`。
pub const OFF_ROW_CAP: u32 = 0x1fc;
pub const OFF_ROW_COUNT: u32 = 0x200;
pub const OFF_ROW_DATA: u32 = 0x204;
pub const OFF_ROW_STRIDE: u32 = 0x208;
/// 内嵌滚动子帧 `+0x20c`。
pub const OFF_SCROLL_CHILD: u32 = 0x20c;
/// 内嵌滚动条布局侧字段（增补三 fact③ ctor＋增补四事实⑤）：下限 `+0x1ec`／上限
/// `+0x1f0`／位 `+0x1f4`（SetPosition 钳 `[下限,上限]` 写位）。
pub const SB_OFF_LOWER: u32 = 0x1ec;
pub const SB_OFF_UPPER: u32 = 0x1f0;
pub const SB_OFF_POS: u32 = 0x1f4;
/// 行框显示/隐藏虚表槽（增补四事实⑤：`vt+0xd4` 显示／`vt+0xd0` 隐藏）。
pub const ROW_SHOW_VT_SLOT: u32 = 0xd4;
pub const ROW_HIDE_VT_SLOT: u32 = 0xd0;
/// 行高 `+0x210`／行距 `+0x214`／内缩 `+0x218`。
pub const OFF_LINE_HEIGHT: u32 = 0x210;
pub const OFF_LINE_GAP: u32 = 0x214;
pub const OFF_INSET: u32 = 0x218;
/// 滚到底支开关 `+0x21c`（ctor 置 1）。
pub const OFF_SCROLL_TAIL_GATE: u32 = 0x21c;
/// 脏位 `+0x220`／二次脏位 `+0x224`／待解析 `+0x228`／待滚尾 `+0x22c`／缓存文本指针 `+0x230`。
pub const OFF_DIRTY: u32 = 0x220;
pub const OFF_DIRTY_2: u32 = 0x224;
pub const OFF_PENDING_PARSE: u32 = 0x228;
pub const OFF_PENDING_SCROLL_TAIL: u32 = 0x22c;
pub const OFF_CACHE_TEXT: u32 = 0x230;
/// 行框旗标字 `+0xc`（`|= [+0x10] | 2` 习语，E-0334 事实⑥ 同形）。
pub const OFF_ROW_FLAGS_C: u32 = 0xc;
pub const OFF_ROW_FLAGS_10: u32 = 0x10;

/// 定义侧：滚动条名 `+0x19c`／行高 `+0x1a0`／行距 `+0x1a4`／内缩 `+0x1a8`／
/// MaxLines `+0x1ac`／掩码字节 `+0x1b0`。
pub const DEF_SCROLLBAR_NAME_OFF: u32 = 0x19c;
pub const DEF_LINE_HEIGHT_OFF: u32 = 0x1a0;
pub const DEF_LINE_GAP_OFF: u32 = 0x1a4;
pub const DEF_INSET_OFF: u32 = 0x1a8;
pub const DEF_MAX_LINES_OFF: u32 = 0x1ac;
pub const DEF_MASK_OFF: u32 = 0x1b0;

/// apply[24] 位门（`test byte ptr [edi + 0x1b0], N`）。
pub const MASK_BIT_LINE_HEIGHT: u8 = 2;
pub const MASK_BIT_LINE_GAP: u8 = 4;
pub const MASK_BIT_INSET: u8 = 1;
pub const MASK_BIT_MAX_LINES: u8 = 8;

/// 序列化 token（属性名表 `framedef::attr_names`）。
pub const TOK_TEXTAREA_LINE_HEIGHT: u32 = 0x1cd;
pub const TOK_TEXTAREA_LINE_GAP: u32 = 0x1ce;
pub const TOK_TEXTAREA_INSET: u32 = 0x1cf;
pub const TOK_TEXTAREA_MAX_LINES: u32 = 0x1d0;

/// FDF 属性名。
pub const ATTR_LINE_HEIGHT: &str = "TextAreaLineHeight";
pub const ATTR_LINE_GAP: &str = "TextAreaLineGap";
pub const ATTR_INSET: &str = "TextAreaInset";
pub const ATTR_MAX_LINES: &str = "TextAreaMaxLines";
pub const ATTR_SCROLL_BAR: &str = "TextAreaScrollBar";

/// apply[24] 一条位门字段（位→定义槽→运行期槽→位门站）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Apply24Field {
    /// `def+0x1b0` 掩码位。
    pub bit: u8,
    /// 定义侧值槽。
    pub def_off: u32,
    /// 运行期落点（MaxLines 经 `FUN_6f0b64d0` 间落 `+0x1f8`）。
    pub rt_off: u32,
    /// 位门站／调用站。
    pub station: u32,
    /// 属性名。
    pub attr: &'static str,
}

/// apply[24] 位表（体序：滚动条名 → 位 2 → 位 4 → 位 1 → 位 8）。
pub const APPLY24_FIELDS: [Apply24Field; 4] = [
    Apply24Field {
        bit: MASK_BIT_LINE_HEIGHT,
        def_off: DEF_LINE_HEIGHT_OFF,
        rt_off: OFF_LINE_HEIGHT,
        station: 0x6f09_487d,
        attr: ATTR_LINE_HEIGHT,
    },
    Apply24Field {
        bit: MASK_BIT_LINE_GAP,
        def_off: DEF_LINE_GAP_OFF,
        rt_off: OFF_LINE_GAP,
        station: 0x6f09_48a6,
        attr: ATTR_LINE_GAP,
    },
    Apply24Field {
        bit: MASK_BIT_INSET,
        def_off: DEF_INSET_OFF,
        rt_off: OFF_INSET,
        station: 0x6f09_48cf,
        attr: ATTR_INSET,
    },
    Apply24Field {
        bit: MASK_BIT_MAX_LINES,
        def_off: DEF_MAX_LINES_OFF,
        rt_off: OFF_MAX_LINES,
        station: 0x6f09_4901,
        attr: ATTR_MAX_LINES,
    },
];
/// 滚动条名绑定站（`def+0x19c` → `FUN_6f095a50(rt+0x20c, …)`）。
pub const APPLY24_SCROLLBAR_STATION: u32 = 0x6f09_4878;
/// MaxLines 落地调用站（`call FUN_6f0b64d0`）。
pub const APPLY24_MAX_LINES_CALL: u32 = 0x6f09_4909;

// ─────────────────────────
// 三、ctor 终态与几何常量
// ─────────────────────────

/// ctor 缺省行高 `+0x210`（`0x3c75c28f`＝0.015f）。
pub const CTOR_LINE_HEIGHT: f32 = f32::from_bits(0x3c75_c28f);
/// ctor 缺省行距 `+0x214`（0）。
pub const CTOR_LINE_GAP: f32 = 0.0;
/// ctor 缺省内缩 `+0x218`（`0x3c23d70a`＝0.01f）。
pub const CTOR_INSET: f32 = f32::from_bits(0x3c23_d70a);
/// ctor 滚到底支开关 `+0x21c`。
pub const CTOR_SCROLL_TAIL_GATE: u32 = 1;
/// 内嵌滚动条 ctor 缺省**宽**因子（`FUN_6f0bd960(0x3cf5c28f)`＝0.03f；增补四勘误行正名：
/// 增补三「子帧高 0.03」读法对调——运行期被绑定子帧模板 Width 覆写，屏 11＝0.0165）。
pub const SCROLLBAR_WIDTH_CTOR: f32 = f32::from_bits(0x3cf5_c28f);
/// 内嵌滚动子帧旗标（`FUN_6f0bf320(0x200)`）。
pub const SCROLL_CHILD_FLAG: u32 = 0x200;
/// 内嵌滚动子帧事件号（`FUN_6f0ab340(0x40100064)` → `FUN_6f0bf290(0, this, 1)`，构造即隐藏）。
pub const SCROLL_CHILD_EVENT: u32 = 0x4010_0064;

/// 几何常量 `2.0f`（`0x6f95ad98`）。
pub const CONST_TWO: f32 = 2.0;
/// 行区上界扣除 `0.0165f`（`0x6f95c758`，位型 `0x3c872b02`）。
pub const TOP_BAND: f32 = f32::from_bits(0x3c87_2b02);
/// 负支对齐 `0.99999f`（`0x6f95c75c`，位型 `0x3f7fff58`）。
pub const NEG_ALIGN: f32 = f32::from_bits(0x3f7f_ff58);

/// 行框影色（`FUN_6f0a9390` 首参；E-0275④ 影站）。
pub const ROW_SHADOW_COLOR_ARGB: u32 = 0xff00_0000;
/// 行框阴影拷贝位移对 `{+0.001f, −0.001f}`（`0x3a83126f`／`0xba83126f`；y-up 域）。
pub const ROW_SHADOW_OFFSET_UI: [f32; 2] =
    [f32::from_bits(0x3a83_126f), f32::from_bits(0xba83_126f)];
/// 行框旗标字 OR 入的命中排除位（`[+0xc] |= [+0x10] | 2`）。
pub const ROW_FLAGS_HIT_EXCLUDE: u32 = 0x2;

/// 单行暂存上限 `0x200` 字节（`mov edi/ecx, 0x200` 两处；事实⑫ 截断语义落码见
/// [`super::rows`]——Storm!#501/#503 cap−1 双通道钳）。
pub const LINE_TEMP_CAP_BYTES: usize = 0x200;

// ─────────────────────────
// 四、增补五（CHATWRAP-EV）锚：断行包装与行串成串体
// ─────────────────────────

/// 断行 UI 域包装 `FUN_6f17fc20`（`ret 0x1c`，7 栈参；E-0334⑦ `FUN_6f17fa90/fb90` 同族
/// 第三包装——arg1/arg2 经 `FUN_6f78a220` 入引擎域→[`WRAP_FORWARD_FN`]→出参经
/// `FUN_6f78a2d0` 回 UI 域；行环调用形 `(柄, edx=当前行首, 高, 断行宽, &消费字节,
/// &行宽域, &下行起点, 0, 0)`）。
pub const WRAP_ENGINE_UI_FN: u32 = 0x6f17_fc20;
/// 断行纯转发 `FUN_6f0cf0f0` → `FUN_6f0d6e10` 断点引擎（E-0111ri/E-0224④ 在档）。
pub const WRAP_FORWARD_FN: u32 = 0x6f0c_f0f0;
/// 续行携色前缀格式化 `FUN_6f0ceea0`（sprintf 行缓冲「|C%2.2x%2.2x%2.2x%2.2x」；守卫
/// cap≥0xb）。
pub const CARRY_PREFIX_FN: u32 = 0x6f0c_eea0;
/// 携色前缀格式串 VA＝`"|C%2.2x%2.2x%2.2x%2.2x"`（大写 `|C` 形）。
pub const CARRY_PREFIX_FMT_VA: u32 = 0x6f95_d510;
/// `|c` 末色探针 `FUN_6f0cef10`（E-0168②：ECX=串、栈参=颜色出参、扫全串记最后未闭合
/// `|c` 色、解析层 alpha 恒 0xff〔AA 解析器栈内即弃〕；E8 恰 1 caller＝行环站）。
pub const LAST_COLOR_PROBE_FN: u32 = 0x6f0c_ef10;
/// Storm!#501 截断拷贝 `FUN_6f120634`（stdcall 3 栈参 `(dst, src, cap)`——cap−1 截断）。
pub const STORM_STRLCPY_FN: u32 = 0x6f12_0634;
/// Storm!#503 截断拼接 `FUN_6f12063a`（同 [`STORM_STRLCPY_FN`] 形）。
pub const STORM_STRLCAT_FN: u32 = 0x6f12_063a;
/// Storm!#507 strdup `FUN_6f120688`（`(src, tag, 行号)` 调试分配形——增补三「行号
/// 0x186」／e0319「(0xacf)」读法；环落槽全量拷贝无二次截断）。
pub const STORM_STRDUP_FN: u32 = 0x6f12_0688;
/// 行解析体 `FUN_6f0b6520` 带内站（E-0325 增补五 B 节逐站）：断行站／色前缀站／首段
/// strncpy 站／末色探针站／ring 覆写 strncpy 站／strdup 非环支站／strdup 环支站。
pub const ROW_LOOP_WRAP_SITE: u32 = 0x6f0b_6644;
pub const ROW_LOOP_CARRY_SITE: u32 = 0x6f0b_6661;
pub const ROW_LOOP_S501_FIRST_SITE: u32 = 0x6f0b_66ad;
pub const ROW_LOOP_PROBE_SITE: u32 = 0x6f0b_66cd;
pub const ROW_LOOP_S501_RING_SITE: u32 = 0x6f0b_6726;
pub const ROW_LOOP_STRDUP_GROW_SITE: u32 = 0x6f0b_6769;
pub const ROW_LOOP_STRDUP_OVERWRITE_SITE: u32 = 0x6f0b_67f0;

// ─────────────────────────
// 五、增补五（事实⑬）滚动条子件与通知锚
// ─────────────────────────

/// `CScrollBar` ctor `FUN_6f0ab630`（E-0052/E-0169 类身份；内嵌 `+0x20c` 子帧）。
pub const SCROLLBAR_CTOR_FN: u32 = 0x6f0a_b630;
/// ctor 尾值事件注册 `FUN_6f0ab340(0x40100064, this, 1)`（旗≠0→观察者
/// `vt+8(0x40100064, a1, a2)`）。
pub const SCROLL_VALUE_REGISTER_FN: u32 = 0x6f0a_b340;
/// ctor 尾第二注册 `FUN_6f0bf290(0, this, 1)`——绑定 **`0x4009006b`**（GameListDelete；
/// 旗==0 走 `FUN_6f056e00` 注销）。增补三事实③括注勘误：此站不是 `0x40100064`。
pub const SCROLL_GAMELIST_REGISTER_FN: u32 = 0x6f0b_f290;
/// GameListDelete 事件号（`0x4009006b`；非滚动通知，增补五勘误二）。
pub const SCROLL_GAMELIST_EVENT: u32 = 0x4009_006b;
/// 值变更发射 `FUN_6f0ab060(滑条, 值)`：写全局事件对象 `0x6fb66388`
/// `{+8=0x40100064, +0x10=值 f32@0x6fb66398}` → 尾跳滑条 `vt+0x10`。
pub const SCROLL_VALUE_EMIT_FN: u32 = 0x6f0a_b060;
/// `CTextArea` 全局事件槽 `FUN_6f0b6000`（thiscall）：`[事件+8]==0x40100064` →
/// `[this+0x220]=1`（重填行标）→ ret 1；`[事件+0x2c]<0` → `FUN_6f0b6430` 次级臂。
pub const TEXTAREA_GLOBAL_EVENT_FN: u32 = 0x6f0b_6000;
/// `slot66` 拇指重排 `FUN_6f0ab550`：`vt+0x114`（`slot69 FUN_6f0ab140` 位算）→
/// 拇指清锚 `FUN_6f0bcb50` → SetPoint 左/底轴门（`[+0x1e4]`）→ 基座 `FUN_6f0bf4f0`。
pub const SCROLL_THUMB_RELAYOUT_FN: u32 = 0x6f0a_b550;
/// `vt[69]` 拇指偏移位算体 `FUN_6f0ab140`（E-0315③ 公式）。
pub const SCROLL_THUMB_OFFSET_FN: u32 = 0x6f0a_b140;
/// 垂直布局拇指锚（`BOTTOM=7←滑条 BOTTOM`，`+0x1e4=1` 轴门）。
pub const THUMB_ANCHOR_BOTTOM: u32 = 7;
/// 水平布局拇指锚（`LEFT=3←滑条 LEFT`，`+0x1e4=0`）。
pub const THUMB_ANCHOR_LEFT: u32 = 3;
/// 滚动条子件属性名（SCROLLBAR 定义族：E-0069 0x1b1/0x1b3/0x1cb＋CONTROL 0x145）。
pub const ATTR_CONTROL_BACKDROP: &str = "ControlBackdrop";
pub const ATTR_SCROLLBAR_INC_FRAME: &str = "ScrollBarIncButtonFrame";
pub const ATTR_SCROLLBAR_DEC_FRAME: &str = "ScrollBarDecButtonFrame";
pub const ATTR_SLIDER_THUMB_FRAME: &str = "SliderThumbButtonFrame";
/// `SliderLayoutVertical`（SCROLLBAR 布局旗标；模板原文在档）。
pub const ATTR_SLIDER_LAYOUT_VERTICAL: &str = "SliderLayoutVertical";
/// `BackdropBackground` 属性名（BACKDROP 帧纹理来源）。
pub const ATTR_BACKDROP_BACKGROUND: &str = "BackdropBackground";
/// `BackdropEdgeFile` 属性名（BACKDROP 九宫边文件）。
pub const ATTR_BACKDROP_EDGE_FILE: &str = "BackdropEdgeFile";

// ─────────────────────────
// 六、增补六（MENU-EV12）锚：增/减钮定位／事件注册与 token／自动重复／滚轮与键盘臂／step_size
// ─────────────────────────

/// 增/减钮定位站 `FUN_6f0abbc0` `[0x6f0abbc0,0x6f0abc87)`（事实⑯）：清锚 `FUN_6f0bcb50`
/// ×2→轴门 `cmp [+0x1e4],0`→每钮一次 `FUN_6f0bd8a0` SetPoint（偏移恒 (0,0)，相对帧＝
/// 滚动条自身布局）；重跑三态＝ctor 尾站／apply[13] 轴写回后／轴 setter。
pub const SCROLLBAR_PLACEMENT_FN: u32 = 0x6f0a_bbc0;
/// 定位站全库直调恰 6 站（C13）：ctor 0x6f0ab7cc／apply[13] 0x6f093dd7／轴 setter
/// 0x6f0954cf／CTextArea ctor 0x6f0b5836／`0x6f0acec7`／`0x6f0b4484`（后两站函数身份
/// 沿留，增补六沿留 1）。
pub const SCROLLBAR_PLACEMENT_CALL_SITES: [u32; 6] = [
    0x6f09_3dd7,
    0x6f09_54cf,
    0x6f0a_b7cc,
    0x6f0a_cec7,
    0x6f0b_4484,
    0x6f0b_5836,
];
/// 轴 setter `FUN_6f0954c0`：`[+0x1e4]←arg`→定位站→slot66（C10–C12）。
pub const SCROLLBAR_AXIS_SETTER_FN: u32 = 0x6f09_54c0;
/// 钮锚清除体 `FUN_6f0bcb50`（C1/C2；拇指清锚同体，e0325f 事实⑬）。
pub const BUTTON_CLEAR_ANCHOR_FN: u32 = 0x6f0b_cb50;
/// SetPoint 原语 `FUN_6f0bd8a0`（C9；e0325f 既档形状）。
pub const BUTTON_SET_POINT_FN: u32 = 0x6f0b_d8a0;
/// SetPoint 锚点 id（点锚＝点中心对齐，拇指 BOTTOM 锚同制）：TOP=1／LEFT=3／RIGHT=5／
/// BOTTOM=7（C4–C8；`THUMB_ANCHOR_*` 两值同址互证）。
pub const SB_ANCHOR_TOP: u32 = 1;
pub const SB_ANCHOR_LEFT: u32 = 3;
pub const SB_ANCHOR_RIGHT: u32 = 5;
pub const SB_ANCHOR_BOTTOM: u32 = 7;
/// CScrollBar 对象字段偏移（⑯/⑱；注意与 `CTextArea` 的 `OFF_ROW_*`／`OFF_SCROLL_CHILD`
/// 同值不同对象）：钮 A/inc `+0x1fc`（B10）／钮 B/dec `+0x200`（B20）／重复累计 `+0x204`
/// （B4）／重复门限 `+0x208`（B5）／武装旗 `+0x20c`（B6）／轴门 `+0x1e4`（C3）／
/// step_size `+0x1f8`（I16）。
pub const SB_OFF_INC_BUTTON: u32 = 0x1fc;
pub const SB_OFF_DEC_BUTTON: u32 = 0x200;
pub const SB_OFF_REPEAT_ACCUM: u32 = 0x204;
pub const SB_OFF_REPEAT_THRESHOLD: u32 = 0x208;
pub const SB_OFF_REPEAT_ARMED: u32 = 0x20c;
pub const SB_OFF_AXIS: u32 = 0x1e4;
pub const SB_OFF_STEP_SIZE: u32 = 0x1f8;
/// CSlider ctor 缺省 step_size（I4：`0x3c23d70a`=0.01f，E-0315③ 既档；apply[11] bit2
/// 以 `xorps [0x6f95a590]`（掩码 `0x80000000`＝abs，D23/D24）写 `[+0x1f8]←abs([def+0x1b8])`）。
pub const SLIDER_CTOR_STEP_SIZE: f32 = f32::from_bits(0x3c23_d70a);
/// 聊天滚动条 step_size＝CTextArea ctor 直写 1.0f（站 0x6f0b58ae，I16）⇒滚轮/±臂/自动
/// 重复/键盘一步＝一行。
pub const CHAT_SCROLL_STEP_SIZE: f32 = 1.0;
/// step_size 直写站（④勘误候选落定：`FUN_6f0ab3b0(1.0,1)` 写 `+0x1f4`（0x6f0b589e），
/// `+0x1f8=1.0f` 为独立直写站）。
pub const CHAT_SCROLL_STEP_WRITE_SITE: u32 = 0x6f0b_58ae;
/// CScrollBar ctor 重复门限（B5：`0x3e000000`=0.125f）。
pub const SB_CTOR_REPEAT_THRESHOLD: f32 = f32::from_bits(0x3e00_0000);
/// CTextArea ctor 滚动条段窗 `[0x6f0b5815,0x6f0b58e6)`（㉑：axis 1 0x6f0b582c→定位站
/// 0x6f0b5836→拇指→宽 0.03 0x6f0b5852→lower/upper→`SetPosition(1.0,1)` 0x6f0b589e→
/// step 直写 0x6f0b58ae→旗 0x200→双注册 0x6f0b58c9/0x6f0b58d9→隐藏 0x6f0b58e6）。
pub const CTEXTAREA_SB_SEGMENT: [u32; 2] = [0x6f0b_5815, 0x6f0b_58e6];

/// 钮 token 族（⑰；J1–J10：imm 0x40110064/65 各恰 2 站＝ctor 注册＋slot3 比较、
/// 0x40110066 恰 3 站＝ctor 注册×2＋slot3 比较——fire 侧零写站，token 经注册链进入
/// 事件域、观察者收到前按桶表项写回 `[事件+8]`（E-0104①））。
pub const BTN_TOKEN_INC: u32 = 0x4011_0064;
pub const BTN_TOKEN_DEC: u32 = 0x4011_0065;
/// 撤武装／释放通知共用 token（B16/B23：两钮 `FUN_6f0bf100(0x40110066,…)` 同 token）。
pub const BTN_TOKEN_RELEASE: u32 = 0x4011_0066;
/// 钮 token imm32 全库普查站（J8–J10）。
pub const BTN_TOKEN_INC_SITES: [u32; 2] = [0x6f0a_b6d1, 0x6f0a_ba7a];
pub const BTN_TOKEN_DEC_SITES: [u32; 2] = [0x6f0a_b768, 0x6f0a_ba6d];
pub const BTN_TOKEN_RELEASE_SITES: [u32; 3] = [0x6f0a_b71a, 0x6f0a_b7b1, 0x6f0a_baf3];
/// 注册原语（首参＝token 透传、桶键硬编码，E1–E10）：`FUN_6f0bf020`→桶 0x40090064
/// （== `glue::evtchain::targets::FAMILY_ROUTER` 同址）；`FUN_6f0bf100`→桶 0x40090065
/// （挂接前置域B|=4、摘尽清 4）；`FUN_6f0bf060`→桶 0x40090067（域B|=8/清 8，E-0169
/// 既档）；`FUN_6f0bf290`→桶 0x4009006b（== `SCROLL_GAMELIST_REGISTER_FN` 同址）。
pub const REG_PRIMITIVE_CLICK_FN: u32 = 0x6f0b_f020;
pub const REG_PRIMITIVE_RELEASE_FN: u32 = 0x6f0b_f100;
pub const REG_PRIMITIVE_DRAG_FN: u32 = 0x6f0b_f060;
/// 钮域B 掩码（⑰）：bit1(2)=按下即触发（槽14 即时支，F2）／bit2(4)=释放通知 0x40090065
/// 在挂（槽15 支，F8）／bit3(8)=拖跟（E-0244 既档）；增/减钮域B＝`2|4|0x80`（B13–B15）
/// ⇒ 单击＝恰好一步（按下触发＋释放通知、释放路径不发 0x40090064〔F11〕）。
pub const CTRL_MASK_PRESS_FIRE: u32 = 2;
pub const CTRL_MASK_RELEASE_NOTIFY: u32 = 4;
pub const CTRL_MASK_DRAG_TRACK: u32 = 8;
pub const SB_BUTTON_DOMAIN_B: u32 = CTRL_MASK_PRESS_FIRE | CTRL_MASK_RELEASE_NOTIFY | 0x80;
/// 域A bit2（mask 4）＝pressed（槽14 所置；自动重复方向判谓词 `FUN_6f0be360(钮A, 4)`，
/// G22–G24；== `glue::mousehit` 按下域语义）。
pub const CTRL_MASK_PRESSED: u32 = 4;
/// 域A 谓词体 `FUN_6f0be360`（E-0169 既档）。
pub const CTRL_DOMAIN_QUERY_FN: u32 = 0x6f0b_e360;
/// 按钮键盘自注册事件 `0x40060064`（B29：钮 ctor `vt+8(0x40060064, 0x40060064)`）；
/// 钮 slot3 `FUN_6f0aac60` 键 0x20 Space/0x201 Enter 或激活 0x40090069→槽59→fire
/// 0x40090064（F16–F18）。
pub const BUTTON_KEY_EVENT: u32 = 0x4006_0064;
pub const BUTTON_ACTIVATE_EVENT: u32 = 0x4009_0069;

/// CScrollBar slot3 接收站 `FUN_6f0aba60`（vt+0xc；事实⑱）：分派 `[事件+8]`——
/// 0x40110064→`SetPosition(+step,1)`＋武装、0x40110065→−step＋武装、0→`vt+0x4c`
/// 转发（0x4009006b）、0x40110066→撤武装、default→尾跳拇指拖拽 `FUN_6f0ab260`。
pub const SCROLLBAR_SLOT3_FN: u32 = 0x6f0a_ba60;
/// 武装 `FUN_6f0abd00`：`[+0x20c]=1`＋`[+0x204]=0`（G15/G16；直调恰 2＝slot3 两臂）。
pub const SCROLLBAR_ARM_FN: u32 = 0x6f0a_bd00;
/// 重复体 `FUN_6f0abd20(dt)`：armed 早退→`acc+=dt`→`acc≤[+0x208]` 早退→`acc−=0.125`→
/// 方向判钮 A 域A bit2→`SetPosition(±step, 1)`（G17–G27）。
pub const SCROLLBAR_REPEAT_FN: u32 = 0x6f0a_bd20;
/// 撤武装 `FUN_6f0ab860`：`repeat_tick(0.0)`＋`[+0x20c]=0`（G28/G29）。
pub const SCROLLBAR_DISARM_FN: u32 = 0x6f0a_b860;
/// 自动重复泵＝slot11（`vt+0x2c`）`FUN_6f0abb20`：基座更新门 `FUN_6f0a3680`（e0325f
/// 既档）真→每帧重复体（G30–G32；按住≥0.125s 后每 0.125s 一步）。
pub const SCROLLBAR_PUMP_FN: u32 = 0x6f0a_bb20;
/// 帧基座更新门 `FUN_6f0a3680`（slot11 基座；模型以显式 `base_update` 入参承载）。
pub const FRAME_BASE_UPDATE_FN: u32 = 0x6f0a_3680;

/// CTextArea 滚轮臂两体（事实⑳）：`FUN_6f0b6430`（delta<0 下滚＝`SetPosition(−step,1)`，
/// `[0x6f0b6430,0x6f0b6454)`）／`FUN_6f0b6460`（delta≥0 上滚＝+step，对称）；直调各恰 2
/// ＝本臂＋键盘 ↓/↑ 臂（H20/H21）。
pub const WHEEL_SCROLL_DOWN_FN: u32 = 0x6f0b_6430;
pub const WHEEL_SCROLL_UP_FN: u32 = 0x6f0b_6460;
/// 滚轮 delta 域 `[事件+0x2c]`（E-0322④；转发体拷 `ev+0x2c`，E16）。
pub const EVENT_OFF_WHEEL_DELTA: u32 = 0x2c;
/// 键盘滚动臂 `FUN_6f0b6070`（slot3 邻带独立体；键码 `[事件+0x10]−0x205` 跳表
/// `0x6f0b60e4` 九项，H24–H26）。
pub const KB_SCROLL_ARM_FN: u32 = 0x6f0b_6070;
pub const KB_JUMP_TABLE: u32 = 0x6f0b_60e4;
/// 键码基（H25：`add eax, 0xfffffdfb`＝−0x205；与 E-0315⑤ 编辑框族 0x204/0x206 错一位
/// ——CTextArea 滚动键族独立钉定）。
pub const KB_SCROLL_KEY_BASE: u32 = 0x205;
/// 滚动交互小体（增补四事实⑤＋H16–H19）：`FUN_6f0b63b0` 位−行框数／`FUN_6f0b63f0`
/// 位+行框数／`FUN_6f0b6490` 位=下限（直调恰 1＝键盘 End 臂）／`FUN_6f0b64b0` 位=上限
/// （直调恰 5＝键盘 Home 臂＋4 屏带站〔屏侧归属沿留〕）——皆尾调 `SetPosition(…,1)`。
pub const SCROLL_PAGE_DOWN_FN: u32 = 0x6f0b_63b0;
pub const SCROLL_PAGE_UP_FN: u32 = 0x6f0b_63f0;
pub const SCROLL_TO_LOWER_FN: u32 = 0x6f0b_6490;
pub const SCROLL_TO_UPPER_FN: u32 = 0x6f0b_64b0;
