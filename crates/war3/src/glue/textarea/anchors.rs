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
