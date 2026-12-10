//! E-0236③⑧ / E-0224① / E-0217①⑧ TEXTBLOCK 上下文与布局带：ctx 字段写方
//! （`FUN_6f0da630`）/ 行高源二选一 / 对齐解码与其编码互逆 / 字体内嵌 ctx 链
//! LRU / 矩形第三分量门 / 对齐消费站锚公式（E-0217⑧ 追加段，2026-12-10）。
//!
//! 证据（本模块纯消费，零新取证）：
//! - **E-0236③**（`FUN_6f0da630` 汇编，RET 0x30=12 dword 栈参）：
//!   - `ctx+0x44` 装载＝`0x6f0da6ed MOV [ESI+0x44],EBX`（第 5 栈参=字体对象；
//!     Ghidra「隐式 ECX」＝usercall 渲染伪影——E-0224 未决 a 闭合）。
//!   - **行高源二选一**：`TEST [EBP+0x2c],4`（引擎位 4=FIXEDSIZE）∧
//!     `TEST [ESI+0x70],0x80`（斜体位）取反 → `FUN_6f0cf000`＝face 像素高
//!     （`(int)(CGxFont+0x1b0)/DAT_6fbbd358`）；否则 `[ESI+0x18]=[EBP+8]` 实参
//!     （帧高链值）。
//!   - `ctx+0x1c = max(源, 2.0f/全局 Y 缩放)`（分子 `0x6f95ad98`=2.0f 钉值）。
//!   - **TEXTBLOCK 嵌入与 LRU**：`EDI=ESI+[font+8]`（字体对象携 ctx 内嵌偏移）→
//!     经典 unlink/头插（`[font+0xc]` 表头）——每次布局把本 ctx 挪到链头。
//!   - `ctx+0x28` 在 ¬(flags&0x80) 时清零（矩形第三分量门控）。
//! - **E-0236⑧**（TEXTBLOCK ctor `FUN_6f17f6e0`）：对齐解码 水平
//!   `&4→2 ∨ [&1∧¬&2→0] ∨ 否则 1`、垂直 `&8→0 ∨ &0x20→2 ∨ 否则 1`
//!   （`&0x10` 与无位同归 1＝不可达态兜底）；vftable `0x6f9645dc`。
//!   与 **E-0224② 旗标合成 `FUN_6f0a9620`**（`+0x21c(0/1/2→8/0x10/0x20)` +
//!   `+0x220(0/1/2→1/2/4)`）互逆——[`block_align`]/[`block_align_bits`] 往返。
//! - **E-0217①**「bit3/5/4→垂直 0/1/2」序误已由 E-0224 勘误 a 订正（0x20→2）。
//! - **E-0217⑧ 增补定谳（2026-12-10 FONT-EV，`evidence/summaries/
//!   e0217-notdef-valign.txt` 面⑧，203 断言）**：
//!   - ①读法精化：垂直 `&0x10`＝**编译器无操作位**（`mov eax,edi; cmovne edi,eax`
//!     自赋 @0x6f17f7dc..，非独立「→1」分支）——与缺省同归 1；
//!   - `FUN_6f17e9c0`＝**旗标位翻译器**（勘正 e0217①「字体对象解析」旧读法；
//!     产品单源 [`crate::font::ENGINE_TO_LAYOUT`]/
//!     `render::frameui::fit_e0334::FLAG_REMAP`）；栈平衡定谳＝ctor 推 9 槽＋
//!     翻译器 ret 零清理滞留 2 槽＝编排壳 11 栈参（ret 0x2c 全清）；
//!   - 编排壳 `FUN_6f0cece0` 11 栈参契约：arg6=句柄出参（成功/失败两路均写回
//!     →node+8）、arg7=垂直→ctx+0x64、arg8=水平→ctx+0x68、arg9=旗标→ctx+0x70；
//!   - **写方族 `FUN_6f0da630` 全图谱（E-0236「+0x10..+0x80 未逐体」沿留闭）**：
//!     +0x18 行高/+0x1c=max(行高,2.0f/缩放)/+0x20..28 矩形/+0x2c=*arg11/
//!     +0x3c/+0x40/+0x6c/+0x88 浮点/+0x44 字体/+0x5c,+0x60 串缓冲/容量/
//!     +0x64 垂直/+0x68 水平/+0x70 旗标＋字体侵入门链＋尾调 `FUN_6f0d7e30`；
//!   - 自动行高核 `FUN_6f0cf000`＝`(float)font+0x1b0/(float)DAT_6fbbd358`
//!     （E-0334 对合）；
//!   - **消费站 `FUN_6f0db0c0`**：总高 ctx+0x84=(n−1)×ctx+0x6c＋n×ctx+0x1c
//!     （n=ctx+0x50）；水平 ctx+0x68 三态（2→+0x20+0x3c / 1→+0x20+0x3c×0.5
//!     〔0.5f@0x6f950d88〕/ 0→+0x20）；垂直 ctx+0x64 三式（0→+0x24+0x40 /
//!     1→(+0x40−总高)×0.5+0x24+总高 / 2→+0x24+总高）——ctx+0x64 唯一消费站
//!     @0x6f0db16b；两锚经 `FUN_6f0e3ab0` 设备矩形归一化→ctx+0x74/0x78
//!     （归一消费面不建模——像素系工程承载见
//!     `render::frameui::text::text_anchor_e0224`）；
//!   - 重排壳 `FUN_6f0d8a10`＝ctx 自身字段往返回灌编排壳（cece0 契约第二调用
//!     方互证，11 栈参独立平衡）。
//!
//! E-0236「ctx `+0x10..+0x80` 写方族未逐体」沿留已由 E-0217⑧-4 全图谱闭（见上）——
//! 本模块承载其偏移常量与已定谳语义；归一化锚消费面（`FUN_6f0e3ab0` 设备矩形出参）
//! 不建模，像素系消费走 `text_anchor_e0224`。

use super::{markup_fixedsize, markup_line_height};

// ─────────────────────────────────────────────────────────────────────────────
// 一、TEXTBLOCK 节点与 ctx 字段面（E-0236③⑧ 定谳偏移）
// ─────────────────────────────────────────────────────────────────────────────

/// TEXTBLOCK vftable（`0x6f9645dc`；node+0 首写，E-0236⑧）。
pub const TEXTBLOCK_VFTABLE: u32 = 0x6f96_45dc;

/// TEXTBLOCK ctor（`FUN_6f17f6e0`；三写 node+0/+4/+8，E-0236⑧）。
pub const TEXTBLOCK_CTOR_FN: u32 = 0x6f17_f6e0;

/// 布局产物写方（`FUN_6f0da630`，E-0236③）。
pub const TEXTBLOCK_LAYOUT_FN: u32 = 0x6f0d_a630;

/// 编排壳（`FUN_6f0cece0`：strlen→`6f0cf4f0`→`6f0d94f0`→`6f0da630`，E-0236③）。
pub const TEXTBLOCK_ORCHESTRATE_FN: u32 = 0x6f0c_ece0;

/// 字体对象内嵌 ctx 偏移字段（`font+8`，E-0236③）。
pub const FONT_EMBED_CTX_OFF: u32 = 0x08;

/// 字体对象内嵌 ctx 链表头字段（`font+0xc`，E-0236③）。
pub const FONT_CTX_LIST_HEAD_OFF: u32 = 0x0c;

/// ctx+0x18＝帧高源值（E-0236③；FIXEDSIZE 时改取 face 像素高）。
pub const CTX_FRAME_HEIGHT_OFF: u32 = 0x18;

/// ctx+0x1c＝行高（`max(源, 2.0/Y缩放)`，E-0236③）。
pub const CTX_LINE_HEIGHT_OFF: u32 = 0x1c;

/// ctx+0x28＝矩形第三分量（¬(flags&0x80) 清零，E-0236③）。
pub const CTX_RECT_Z_OFF: u32 = 0x28;

/// ctx+0x2c＝基色 dword（`|c`/`|r` 复位的基色，E-0224③）。
pub const CTX_BASE_COLOR_OFF: u32 = 0x2c;

/// ctx+0x2f＝基色 alpha 字节（`|c` 顶点色 alpha 恒取此字节，E-0224③）。
pub const CTX_BASE_ALPHA_OFF: u32 = 0x2f;

/// ctx+0x44＝字体对象（第 5 栈参直写，E-0236③ 定谳）。
pub const CTX_FONT_OFF: u32 = 0x44;

/// ctx+0x6c＝行距（槽66 路径恒 0，E-0224①）。
pub const CTX_LINE_SPACING_OFF: u32 = 0x6c;

/// ctx+0x70＝块旗标 dword（影位 1 / 斜体位 0x80，E-0234① + E-0215④）。
pub const CTX_FLAGS_OFF: u32 = 0x70;

/// ctx+0x88＝字符间距（CTextFrame `+0x218` 经第 7 参入，E-0224②）。
pub const CTX_CHAR_SPACING_OFF: u32 = 0x88;

/// 块旗标：影拷贝触发位（`FUN_6f0cea80` OR 1；d7e30 尾门，E-0234①）。
pub const CTX_FLAG_SHADOW: u32 = 0x1;

/// 块旗标：斜体位（`+0x70` 字节位；矩形第三分量门 + 影拷贝 z 子门，E-0215④）。
pub const CTX_FLAG_ITALIC: u32 = 0x80;

/// 行高下限分子（`0x6f95ad98`=2.0f，E-0236③ 钉值）。
pub const LINE_HEIGHT_FLOOR_NUM: f32 = 2.0;

// ─────────────────────────────────────────────────────────────────────────────
// 二、行高源二选一（E-0236③）
// ─────────────────────────────────────────────────────────────────────────────

/// 行高源（`TEST [EBP+0x2c],4 ∧ ¬TEST [ESI+0x70],0x80`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineHeightSource {
    /// 帧高链值（`[ESI+0x18]=[EBP+8]` 实参；槽66 `FUN_6f0999d0` 形）。
    FrameHeight,
    /// face 像素高（`FUN_6f0cf000` = `(int)(CGxFont+0x1b0)/DAT_6fbbd358`；
    /// 仅 FIXEDSIZE（引擎位 4）∧ 非斜体）。
    FacePixelHeight,
}

/// 行高源选择（E-0236③ 双条件：引擎位 4 ∧ ¬(ctx+0x70 & 0x80)）。
///
/// `font_flags`=FDF FontFlags 位集（[`markup_fixedsize`] 走两级位链），
/// `ctx_flags`=TEXTBLOCK 块旗标 dword（[`CTX_FLAGS_OFF`]）。
pub fn line_height_source(font_flags: u32, ctx_flags: u32) -> LineHeightSource {
    if markup_fixedsize(font_flags) && ctx_flags & CTX_FLAG_ITALIC == 0 {
        LineHeightSource::FacePixelHeight
    } else {
        LineHeightSource::FrameHeight
    }
}

/// ctx 行高（`ctx+0x1c = max(源, 2.0/全局 Y 缩放)`，E-0236③）。
///
/// `face_pixel_height`=CGxFont `+0x1b0`（像素高，E-0224② 度量初始化）；仅
/// [`LineHeightSource::FacePixelHeight`] 支消费（除以 `y_scale`＝`DAT_6fbbd358`）。
pub fn ctx_line_height(
    source: LineHeightSource,
    frame_height: f32,
    face_pixel_height: f32,
    y_scale: f32,
) -> f32 {
    let value = match source {
        LineHeightSource::FrameHeight => frame_height,
        LineHeightSource::FacePixelHeight => face_pixel_height / y_scale,
    };
    markup_line_height(value, y_scale)
}

// ─────────────────────────────────────────────────────────────────────────────
// 三、对齐解码与其编码互逆（E-0236⑧ × E-0224②）
// ─────────────────────────────────────────────────────────────────────────────

/// 对齐解码结果（0/1/2 值域——水平=JustH 左/中/右、垂直=JustV 顶/中/底）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockAlign {
    /// 水平（0=左 / 1=中 / 2=右；写 `ctx+0x68`）。
    pub horizontal: u32,
    /// 垂直（0=顶 / 1=中 / 2=底；写 `ctx+0x64`）。
    pub vertical: u32,
}

/// TEXTBLOCK 壳对齐解码（`FUN_6f17f6e0`，E-0236⑧）：
/// 水平 `&4→2 ∨ [&1∧¬&2→0] ∨ 否则 1`；垂直 `&8→0 ∨ &0x20→2 ∨ 否则 1`。
pub fn block_align(nibble: u32) -> BlockAlign {
    let horizontal = if nibble & 0x4 != 0 {
        2
    } else if nibble & 0x1 != 0 && nibble & 0x2 == 0 {
        0
    } else {
        1
    };
    let vertical = if nibble & 0x8 != 0 {
        0
    } else if nibble & 0x20 != 0 {
        2
    } else {
        1
    };
    BlockAlign {
        horizontal,
        vertical,
    }
}

/// 旗标合成侧编码（`FUN_6f0a9620`，E-0224②）：`+0x21c(0/1/2→8/0x10/0x20)` +
/// `+0x220(0/1/2→1/2/4)`——与 [`block_align`] 互逆（越界值按兜底 1 编码=0x2/0x10）。
pub fn block_align_bits(horizontal: u32, vertical: u32) -> u32 {
    let h = match horizontal {
        0 => 0x1,
        2 => 0x4,
        _ => 0x2,
    };
    let v = match vertical {
        0 => 0x8,
        2 => 0x20,
        _ => 0x10,
    };
    h | v
}

// ─────────────────────────────────────────────────────────────────────────────
// 四、ctx 内嵌链 LRU（E-0236③：每次布局 unlink/头插）
// ─────────────────────────────────────────────────────────────────────────────

/// 字体对象内嵌 ctx 链（`font+0xc` 表头；每次布局把本 ctx 挪到链头）。
///
/// 模型边界：只承载**活跃序**（`touch` 后的链序）——容量/逐出策略未取证（原版不
/// 逐出，只维护活跃序），故不实现淘汰。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BlockChain {
    order: Vec<u32>,
}

impl BlockChain {
    /// 空链。
    pub fn new() -> Self {
        Self::default()
    }

    /// 布局触达：把 `ctx` 挪到链头（unlink + 头插），返回其新序位（恒 0）。
    pub fn touch(&mut self, ctx: u32) -> usize {
        self.order.retain(|&c| c != ctx);
        self.order.insert(0, ctx);
        0
    }

    /// 链序（头=最近布局）。
    pub fn order(&self) -> &[u32] {
        &self.order
    }

    /// 链长。
    pub fn len(&self) -> usize {
        self.order.len()
    }

    /// 是否空链。
    pub fn is_empty(&self) -> bool {
        self.order.is_empty()
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 五、矩形第三分量门（E-0236③：ctx+0x28 在 ¬(flags&0x80) 时清零）
// ─────────────────────────────────────────────────────────────────────────────

/// 矩形第三分量取值：块旗标含斜体位（0x80）时保 `z`，否则清零。
pub fn ctx_rect_z(ctx_flags: u32, z: f32) -> f32 {
    if ctx_flags & CTX_FLAG_ITALIC != 0 {
        z
    } else {
        0.0
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 六、ctx 字段图谱扩面＋对齐消费站（E-0217⑧ 追加段，2026-12-10 FONT-W 消费刀；
//     摘要=evidence/summaries/e0217-notdef-valign.txt 面⑧ ⑧-3/4/5/6/7 节）
// ─────────────────────────────────────────────────────────────────────────────

/// ctx+0x20＝矩形 x（`movq [esi+0x20]` 双写 arg2[0..8] 前半；E-0217⑧-4 站
/// @0x6f0da6ab）。
pub const CTX_RECT_X_OFF: u32 = 0x20;

/// ctx+0x24＝矩形 y（同上双写后半；`FUN_6f0db0c0` 垂直锚基址）。
pub const CTX_RECT_Y_OFF: u32 = 0x24;

/// ctx+0x3c＝矩形宽（arg3 浮点 @0x6f0da68e；`FUN_6f0db0c0` 水平锚宽项）。
pub const CTX_RECT_W_OFF: u32 = 0x3c;

/// ctx+0x40＝矩形高（arg4 浮点 @0x6f0da698；垂直锚高项）。
pub const CTX_RECT_H_OFF: u32 = 0x40;

/// ctx+0x50＝行数 n（`FUN_6f0db0c0` 总高公式输入；写方=`FUN_6f0d7e30`，
/// E-0217 新沿留项——本模块只承载读面偏移）。
pub const CTX_ROW_COUNT_OFF: u32 = 0x50;

/// ctx+0x5c＝串缓冲（memcpy 目的 @0x6f0da681；重排壳 edx←+0x5c 往返）。
pub const CTX_TEXT_BUF_OFF: u32 = 0x5c;

/// ctx+0x60＝串缓冲容量（断言 GxuFontUtil.cpp:0x5bf/0x5c1 双站域）。
pub const CTX_TEXT_CAP_OFF: u32 = 0x60;

/// ctx+0x64＝垂直对齐值（arg7 @0x6f0da6be 写、`FUN_6f0db0c0` @0x6f0db16b
/// **唯一消费站**——E-0217⑧-6 定谳）。
pub const CTX_VALIGN_OFF: u32 = 0x64;

/// ctx+0x68＝水平对齐值（arg8 @0x6f0da6c4 写；双消费站=d7e30 @0x6f0d7fe9＋
/// db0c0 @0x6f0db140 门族）。
pub const CTX_HALIGN_OFF: u32 = 0x68;

/// ctx+0x74＝水平锚归一化（x锚 ÷ 设备矩形宽；`FUN_6f0e3ab0` 出参域——
/// 归一消费面不建模，偏移仅登记）。
pub const CTX_ANCHOR_X_NORM_OFF: u32 = 0x74;

/// ctx+0x78＝垂直锚归一化（y锚 ÷ 设备矩形高；同上）。
pub const CTX_ANCHOR_Y_NORM_OFF: u32 = 0x78;

/// ctx+0x84＝总高（`FUN_6f0db0c0` @0x6f0db128 写＝(n−1)×行距＋n×行高）。
pub const CTX_TOTAL_HEIGHT_OFF: u32 = 0x84;

/// 重排壳（`FUN_6f0d8a10`，E-0217⑧-7：ctx 自身字段往返回灌编排壳
/// `FUN_6f0cece0`——arg1←+0x18/arg2←&+0x20/arg3←+0x3c/arg4←+0x40/arg5←+0x6c/
/// arg6=&out/arg7←+0x64/arg8←+0x68/arg9←+0x70/arg10←&+0x2c/arg11←+0x88、
/// this←ctx+0x44、edx←ctx+0x5c；11 栈参独立平衡＝cece0 契约第二调用方互证）。
pub const TEXTBLOCK_RELAYOUT_FN: u32 = 0x6f0d_8a10;

/// 自动行高核（`FUN_6f0cf000`，E-0217⑧-5：`(float)font+0x1b0/(float)
/// DAT_6fbbd358`——`font+0x1b0`=+0xa4 字号直拷；E-0236③ 行高源
/// [`LineHeightSource::FacePixelHeight`] 的调用站）。
pub const AUTO_LINE_HEIGHT_FN: u32 = 0x6f0c_f000;

/// ctx 域对齐锚（消费站 `FUN_6f0db0c0` 等价形，E-0217⑧-6 逐式机械转录；
/// 引擎坐标系——rect_x/rect_y 为 ctx+0x20/0x24、宽高为 +0x3c/0x40）。
///
/// - 水平（`ctx+0x68`）：2→`rect_x+rect_w`；1→`rect_x+rect_w×0.5`
///   （0.5f@0x6f950d88）；0（else）→`rect_x`。
/// - 垂直（`ctx+0x64`，唯一消费站）：0→`rect_y+rect_h`；
///   1→`(rect_h−total_height)×0.5+rect_y+total_height`；
///   2（else）→`rect_y+total_height`。
///
/// 归一化锚（÷设备矩形→ctx+0x74/0x78）不在本形（`FUN_6f0e3ab0` 出参域
/// 不建模）；像素系工程承载见
/// `crate::render::frameui::text::text_anchor_e0224`（换算到顶行在上像素系，
/// 与本函数 ctx 域逐值对合）。
pub fn align_anchor_e0217(
    horizontal: u32,
    vertical: u32,
    rect_x: f32,
    rect_y: f32,
    rect_w: f32,
    rect_h: f32,
    total_height: f32,
) -> [f32; 2] {
    let anchor_x = match horizontal {
        2 => rect_x + rect_w,
        1 => rect_x + rect_w * 0.5,
        _ => rect_x,
    };
    let anchor_y = match vertical {
        0 => rect_y + rect_h,
        1 => (rect_h - total_height) * 0.5 + rect_y + total_height,
        _ => rect_y + total_height,
    };
    [anchor_x, anchor_y]
}

/// 总高（消费站 `FUN_6f0db0c0` ctx+0x84 写式：`(n−1)×行距＋n×行高`；
/// n=ctx+0x50 行数、行距=ctx+0x6c、行高=ctx+0x1c。与
/// `crate::font::raster::LineMetrics::total_height` 同式——此处为 ctx 域
/// 逐值形〔行距显式入参〕，彼处为 `LineMetrics` 承载形〔行距恒 0〕）。
pub fn total_height_e0217(row_count: usize, line_height: f32, line_spacing: f32) -> f32 {
    if row_count == 0 {
        0.0
    } else {
        (row_count - 1) as f32 * line_spacing + row_count as f32 * line_height
    }
}
