//! tooltip 帧本体（CToolTipWar3）＋行集链＋终局布局＋处理器四门（E-0333 增补
//! （HUD-EV3）Q3 消费；HUD-W3 纯消费写码窗，2026-12-06；零 REA job、零
//! War3.exe）。
//!
//! 档位：行集链·终局布局·处理器＝**执行台向量档**（emu §2 V1–V6，测试逐条
//! 机械解析对拍）；帧本体 ctor/惰取＝**整函数钉转录档**（派生 96 条＋基 341
//! 条＋惰取 51 条；测试标「静态钉级」）。
//!
//! - **惰取** `FUN_6f34f8b0`：`[CGameUI+0x1cc]` 非零即返；否则 alloc 0x188B
//!   （CGameUI.cpp:0x18f6）→派生 ctor `FUN_6f384d50(tip, [CGameUI+0x428], 1)`
//!   →存 `[CGameUI+0x1cc]`→锚 `FUN_6f0bd8a0(tip, slot=8, rel=[CGameUI+0x428],
//!   id=8, 0, 0.1625, 1)`——**tooltip 位置恒此锚**（构建体 `FUN_6f3ac2c0` 无
//!   任何锚写）。
//! - **行集链三步**：①`vt+0x74`＝`FUN_6f3b4470`：盖≠0 ⇒ `[+0x124]=盖、
//!   [+0x178]=1`；盖=0 两字段不动（V5）。②包装 `FUN_6f3b3f40`（ret 0x1c＝7
//!   栈参）：行1 NULL ⇒ 全链零记录（V3）；`vt+0x78`（＝`FUN_6f38f800`，清
//!   `[+0x184]`）恰一次；行3 非空 ⇒ 写渲染3(+0x180)＋`[+0x184]=1`；尾调
//!   核 `FUN_6f3b3de0(tip, 行1, 行2, 成本1, 成本2, 0, 0, 尾参)`——**包装自身
//!   的成本3 参不转发**（字节钉站 0x6f3ac6bc 面；第 5/6 栈参恒 0）。③核：
//!   行1 NULL ⇒ 全跳；第 6 参≠0 ⇒ `vt+0x78`（包装路恒 0）；渲染1(+0x128)=
//!   行1；行2 非空 ⇒ 渲染2(+0x12c)=行2＋`[+0x174]=1`（空 ⇒ 不写、旗不动
//!   ——V4）；成本 k=1..3 非零 ⇒ wsprintf `"%d"`@`0x6f952fb0` → 写
//!   `[+0x130+4(k−1)]`＋旗 `[+0x164+4k]=1`（V2：旗 +0x164=0、+0x168=+0x16c=
//!   1——**写方＝旗槽 +1 偏移**）；尾调 `vt+0x6c(尾参)`。
//! - **终局布局** `vt+0x6c`＝`FUN_6f3bc700`（202 条，vt-only）：显示环
//!   i=0..3：旗 `[+0x164+4i]`==0 ⇒ 跳过且**游标不推进**；≠0 ⇒ 图标/成本渲染
//!   按当前游标成对消耗（**动态配对定谳**＝写方旗 +1 槽与跳过驻留互补——
//!   V2 显序 pair0,pair1、隐序 pair2,pair3；图标皮肤序 `[icon+0x14]`≠游标 ⇒
//!   `FUN_6f324ad0(名表[0x6f98e2a0+4i],0)`＋`FUN_6f0c11e0`＋`[icon+0x14]=i`，
//!   名表＝ToolTipMana/Gold/Lumber/SupplyIcon）；隐环自 shown 起
//!   `FUN_6f0bf8d0`（每对图标先、渲染后）；渲染2 重锚（shown≠0 ⇒ rel=图标0，
//!   否则渲染1；slot0、id6、0、−0.005、1）＋显；渲染3 重锚（`[+0x174]`≠0 ⇒
//!   rel=渲染2，否则 shown≠0 ⇒ 图标0，否则渲染1）＋显；宽＝max(测宽(渲染1),
//!   0.20999999344348907)+0.01（V1＝0.2199999988079071）；高＝渲染1 高＋
//!   (shown≠0?0.013375001028180122:0)＋子对象高＋(行2?渲染2 高+0.005:0)＋
//!   (行3?渲染3 高+0.005:0)+0.01（f32 逐步舍入；V1＝0.07999999076128006、
//!   V2＝0.09337499737739563）；`[+0x178]=1`。
//! - **显隐门与处理器**：`vt+0x68`＝`FUN_6f0ba100` 门＝`[+0x90]≠0 ∧ 父
//!   [+0x94]≠0 ∧ 自身[+0x94]==0`；`vt+0x64`＝`FUN_6f0b96b0` 门＝
//!   `[+0x94]≠0`。处理器 `FUN_6f3a7400(ecx=资源条, 事件)` 四门：观察者门
//!   `FUN_6f350ac0()`≠0 ⇒ 全静（V6）；偏好 0x2a 关 ⇒ 全静（V6）；惰取空 ⇒
//!   静；事件 `[+8]==5` ⇒ 路由构建体 `FUN_6f3ac2c0(bar, [evt+0xc])`（V6 进
//!   入）；否则离开 ⇒ `[tip+0x90]=0`＋`vt+0x64` 恰一次＋`[bar+0x158]=0`、
//!   `[bar+0x15c]=0`、不路由构建体（V6 离开）。观察者门与偏好门的先后未单
//!   独向量（两 outcome 同为全静）——按档文叙序落「观察者先」。
//! - **与 HUD-W2 构建体的衔接**：[`tooltip::build`] 产出的行集经
//!   [`replay_build`] 进本帧（[`TooltipOp::LineSet`] 走 [`TipFrame::row_set`]
//!   ——接的是构建体，不接屏上）；[`super::hover`] 的 H9 面补同门
//!   （惰取空 ⇒ 静）。
//!
//! **有意口径**：渲染高度/测宽＝vt+0x1c getter 与 `FUN_6f0c0580`（执行台为
//! 替身桩）——显式输入字段 [`RenderCell::height`]／[`RenderCell::width_measure`]
//! 承载；渲染3 重锚的 slot/x/y/inv 未被向量钉（只钉 rel/id6）——按 ctor 形
//! 状（slot0、0、−0.005、1）承载并注记；行3 空串门与行2 同形（V4 只向量了
//! 行2 面）如实注记；子对象高 getter 未钉（向量中子对象缺席＝0）。**屏上
//! 发射不在本模型**（登记不造帧——终局布局出 quad 的入口清单见 e0333.md
//! 消费注记三；该清单已由 HUD-W5 消费＝[`crate::game_hud::emission::tip_quads`]
//! ——本帧终态（宽高/旗/缓冲）为其发射面输入）。
//!
//! 验收＝`tests/battle_hud_e0333c.rs`（emu §2 第 29–64 行 V1–V6；static §1/
//! §2/§3/§4/§5 钉值）。

use super::tooltip::TooltipOp;
use crate::game_hud::simple_render::{self, SimpleRender};

// ─────────────────────────
// 类锚（static §1/§3/§5 钉值）
// ─────────────────────────

/// 惰取体 `FUN_6f34f8b0`（51 条钉）。
pub const LAZY_GET_VA: u32 = 0x6f34_f8b0;
/// CGameUI tooltip 槽 `[CGameUI+0x1cc]`。
pub const CGAMEUI_TIP_SLOT_OFF: usize = 0x1cc;
/// CGameUI 锚相对帧槽 `[CGameUI+0x428]`。
pub const CGAMEUI_ANCHOR_REL_OFF: usize = 0x428;
/// 惰取分配块 0x188B（CGameUI.cpp:0x18f6）。
pub const LAZY_ALLOC: u32 = 0x188b;
/// 惰取分配断言行。
pub const LAZY_ALLOC_LINE: u32 = 0x18f6;
/// CGameUI 源文件串。
pub const CGAMEUI_FILE: &str = "CGameUI.cpp";
/// CToolTipWar3 派生 ctor `FUN_6f384d50`（96 条钉）。
pub const DERIVED_CTOR_VA: u32 = 0x6f38_4d50;
/// CToolTip 基 ctor `FUN_6f384770`（341 条钉）。
pub const BASE_CTOR_VA: u32 = 0x6f38_4770;
/// 派生虚表。
pub const VT: u32 = 0x6f98_f364;
/// 基虚表。
pub const BASE_VT: u32 = 0x6f98_f2e4;
/// 派生 COL。
pub const COL: u32 = 0x6fa8_7a24;
/// 基 COL。
pub const BASE_COL: u32 = 0x6fa8_79d4;
/// 基 vt+0x6c（派生覆写）。
pub const BASE_VT_LAYOUT_VA: u32 = 0x6f3b_c3d0;

/// vt 槽：隐（+0x64）＝`FUN_6f0b96b0`。
pub const VT_HIDE_OFF: usize = 0x64;
/// vt 槽：显（+0x68）＝`FUN_6f0ba100`。
pub const VT_SHOW_OFF: usize = 0x68;
/// vt 槽：终局布局（+0x6c）＝`FUN_6f3bc700`。
pub const VT_LAYOUT_OFF: usize = 0x6c;
/// vt 槽：盖记录（+0x74）＝`FUN_6f3b4470`。
pub const VT_COVER_SET_OFF: usize = 0x74;
/// vt 槽：清行3旗（+0x78）＝`FUN_6f38f800`（基 `0x6f38f7c0`＋`[+0x184]=0`）。
pub const VT_PREP_OFF: usize = 0x78;
/// 隐体。
pub const HIDE_VA: u32 = 0x6f0b_96b0;
/// 显体。
pub const SHOW_VA: u32 = 0x6f0b_a100;
/// 终局布局体。
pub const LAYOUT_VA: u32 = 0x6f3b_c700;
/// 盖记录体。
pub const COVER_SET_VA: u32 = 0x6f3b_4470;
/// 清行3旗体。
pub const PREP_VA: u32 = 0x6f38_f800;

/// 行集包装 `FUN_6f3b3f40`（31 条钉；ret 0x1c＝7 栈参；E8 恰 11）。
pub const WRAPPER_VA: u32 = 0x6f3b_3f40;
/// 行集核 `FUN_6f3b3de0`（103 条钉；ret 0x1c；E8 恰 11）。
pub const CORE_VA: u32 = 0x6f3b_3de0;
/// 处理器 `FUN_6f3a7400`（37 条钉）。
pub const HANDLER_VA: u32 = 0x6f3a_7400;
/// 构建体（[`super::tooltip::BUILDER_VA`] 同值）。
pub const BUILDER_VA: u32 = 0x6f3a_c2c0;
/// `"%d"` 格式串 VA。
pub const FMT_D_VA: u32 = 0x6f95_2fb0;
/// `"%d"` 格式串原文。
pub const FMT_D: &str = "%d";
/// 渲染3 初值 `" "` VA。
pub const RENDER3_INIT_VA: u32 = 0x6f96_5c00;
/// 渲染3 初值原文。
pub const RENDER3_INIT: &str = " ";
/// CToolTipWar3 源文件串。
pub const TIP_FILE: &str =
    "D:\\BuildServer\\3\\work-git\\warcraft3-repository\\War3\\Source\\UI/CToolTipWar3.cpp";

// ─────────────────────────
// 字段槽
// ─────────────────────────

/// 渲染1（ToolTipName 白）`[+0x128]`。
pub const RENDER1_OFF: usize = 0x128;
/// 渲染2（ToolTipDesc 灰）`[+0x12c]`。
pub const RENDER2_OFF: usize = 0x12c;
/// 渲染3 `[+0x180]`。
pub const RENDER3_OFF: usize = 0x180;
/// 成本渲染 `[+0x130+4i]`。
pub const COST_RENDER_OFF: usize = 0x130;
/// 图标 `[+0x140+4i]`。
pub const ICON_OFF: usize = 0x140;
/// 子对象 `[+0x150]`。
pub const CHILD_OFF: usize = 0x150;
/// 背景帧 `[+0xcc]`。
pub const BG_OFF: usize = 0xcc;
/// 父帧 `[+0x124]`。
pub const PARENT_OFF: usize = 0x124;
/// `[+0x84]`（ctor =8）。
pub const FIELD_84_OFF: usize = 0x84;
/// 显隐位 `[+0x90]`。
pub const SHOW_FLAG_OFF: usize = 0x90;
/// 自身 `[+0x94]`。
pub const SELF_94_OFF: usize = 0x94;
/// ctor 旗 `[+0x154+4i]`（=4）。
pub const FLAG4_OFF: usize = 0x154;
/// 成本旗 `[+0x164+4i]`（ctor =0；全 .text 零写站＝保留槽 0 号）。
pub const COST_FLAG_OFF: usize = 0x164;
/// 行2 旗 `[+0x174]`。
pub const NAME_FLAG_OFF: usize = 0x174;
/// 脏位 `[+0x178]`。
pub const DIRTY_OFF: usize = 0x178;
/// 基 ctor `[+0x17c]`（=1）。
pub const BASE_17C_OFF: usize = 0x17c;
/// 行3 旗 `[+0x184]`。
pub const UTIP_FLAG_OFF: usize = 0x184;
/// 图标皮肤序缓存 `[icon+0x14]`（ctor −1）。
pub const ICON_SKIN_OFF: usize = 0x14;

// ─────────────────────────
// ctor/布局常数（static §4 钉值；f32 按值定义）
// ─────────────────────────

/// tooltip 锚 y＝0.1625（惰取；位型 0x3e266666）。
pub const LAZY_ANCHOR_Y: f32 = 0.1625;
/// 惰取锚（slot=8, rel=[CGameUI+0x428], id=8, x=0, inv=1）。
pub const LAZY_ANCHOR: (usize, usize, f32, u32) = (8, 8, 0.0, 1);
/// 派生 ctor 宽 0.21 三连（tip/渲染2/渲染3；位型 0x3e570a3d）。
pub const CTOR_WIDTH: f32 = 0.21;
/// 终局最小宽 0.20999999344348907（`[0x6f994ec4]`）。
pub const MIN_WIDTH: f32 = 0.20999999344348907;
/// 成本行高 0.013375001028180122（`[0x6f994e88]`）。
pub const COST_ROW_HEIGHT: f32 = 0.013375001028180122;
/// 行间隙 0.005（`[0x6f95be18]`；位型 0x3ba3d70a）。
pub const ROW_GAP: f32 = 0.005;
/// 布局内边距 0.01（`[0x6f95be1c]`）。
pub const PADDING: f32 = 0.01;
/// 行锚 y＝−0.005（位型 0xbba3d70a）。
pub const LINE_ANCHOR_Y: f32 = -0.005;
/// 渲染1 锚 x＝0.005（位型 0x3ba3d70a）。
pub const RENDER1_ANCHOR_X: f32 = 0.005;
/// 图标 0 锚 y＝−0.0040000001899898052（位型 0xbb83126f；勘误 K11——EV3
/// static 摘要「0xbb83d70a=−0.0040234」为错值：全镜像 .text imm32 恰 0 站，
/// 真值＝`0x6f384af1` 原始字节 `c7 44 24 04 6f 12 83 bb`；E-0333 增补
/// （HUD-EV5）§E/勘误表。字面量不分组＝逐位对拍过（分组形抄丢 0 即翻位
/// 型——手抄须机械对拍教训））。
pub const ICON0_ANCHOR_Y: f32 = -0.0040000001899898052;
/// 图标 0 锚 y 位型。
pub const ICON0_ANCHOR_Y_BITS: u32 = 0xbb83_126f;
/// 图标步进 x＝0.00625（位型 0x3bcccccd）。
pub const ICON_STEP_X: f32 = 0.006_25;
/// 成本渲染锚 x＝0.003125（位型 0x3b4ccccd）。
pub const COST_ANCHOR_X: f32 = 0.003_125;
/// 图标边长 0.00937500037252903（位型 0x3c19999a）。
pub const ICON_SIZE: f32 = 0.009_375_000;
/// 图标边长位型。
pub const ICON_SIZE_BITS: u32 = 0x3c19_999a;
/// 子对象锚 x＝0.00699999975040555（位型 0x3be56041——非 0.007 最近值）。
pub const CHILD_ANCHOR_X: f32 = 0.006_999_999_7504_0555;
/// 子对象锚 x 位型。
pub const CHILD_ANCHOR_X_BITS: u32 = 0x3be5_6041;
/// 子对象锚 y＝0.0056875（位型 0x3bba5e35）。
pub const CHILD_ANCHOR_Y: f32 = 0.005_6875;
/// 子对象锚（slot=6, rel=tip, id=6）。
pub const CHILD_ANCHOR: (usize, usize) = (6, 6);
/// 子对象分配块 0x160B（flag 参≠0 才建）。
pub const CHILD_ALLOC: u32 = 0x160b;
/// 子对象 ctor `FUN_6f37e860`。
pub const CHILD_CTOR_VA: u32 = 0x6f37_e860;
/// 子对象显体 `FUN_6f3a9190`。
pub const CHILD_SHOW_VA: u32 = 0x6f3a_9190;
/// 子对象隐体 `FUN_6f399fd0`。
pub const CHILD_HIDE_VA: u32 = 0x6f3a_9fd0;
/// 图标 ctor `FUN_6f0bfbd0`（0xe8B）。
pub const ICON_CTOR_VA: u32 = 0x6f0b_fbd0;
/// 图标分配块。
pub const ICON_ALLOC: u32 = 0xe8b;
/// 背景帧 ctor `FUN_6f0c30a0`（0x34B）。
pub const BG_CTOR_VA: u32 = 0x6f0c_30a0;
/// 背景分配块。
pub const BG_ALLOC: u32 = 0x34b;
/// 背景边名。
pub const BG_BORDER_NAME: &str = "ToolTipBorder";
/// 背景底名。
pub const BG_NAME: &str = "ToolTipBackground";
/// 背景边名 VA。
pub const BG_BORDER_VA: u32 = 0x6f98_fddc;
/// 背景底名 VA。
pub const BG_NAME_VA: u32 = 0x6f98_fdec;
/// 背景 alpha。
pub const BG_ALPHA: u32 = 0xff;
/// 背景 +0x38 比例。
pub const BG_SCALE: f32 = 0.01;
/// 背景角值 0x3af9096c×4。
pub const BG_CORNER_BITS: u32 = 0x3af9_096c;
/// 键 ToolTipName。
pub const KEY_NAME: &str = "ToolTipName";
/// 键 ToolTipDesc。
pub const KEY_DESC: &str = "ToolTipDesc";
/// 键 ToolTipCost。
pub const KEY_COST: &str = "ToolTipCost";
/// 键 VA（ToolTipName/ToolTipDesc/ToolTipCost）。
pub const KEY_VA: [u32; 3] = [0x6f99_4978, 0x6f99_4984, 0x6f99_4990];
/// 色白（渲染1/渲染3）。
pub const COLOUR_WHITE: u32 = 0xffff_ffff;
/// 色灰（渲染2）。
pub const COLOUR_GREY: u32 = 0xff91_9090;
/// 色金（成本渲染）。
pub const COLOUR_GOLD: u32 = 0xfffe_d312;
/// 图标黑。
pub const COLOUR_BLACK: u32 = 0xff00_0000;
/// 图标名表基 `[0x6f98e2a0+4i]`。
pub const ICON_NAME_TABLE_VA: u32 = 0x6f98_e2a0;
/// 图标名表（按游标序；串 VA 0x6f98e3d4/e3e4/e3f4/e408）。
pub const ICON_NAMES: [&str; 4] = [
    "ToolTipManaIcon",
    "ToolTipGoldIcon",
    "ToolTipLumberIcon",
    "ToolTipSupplyIcon",
];
/// 图标名串 VA。
pub const ICON_NAME_VA: [u32; 4] = [0x6f98_e3d4, 0x6f98_e3e4, 0x6f98_e3f4, 0x6f98_e408];
/// 基 ctor 旗初值 `[+0x154+4i]=4`。
pub const FLAG4_INIT: u32 = 4;
/// 成本旗初值 `[+0x164+4i]=0`。
pub const COST_FLAG_INIT: u32 = 0;
/// `[+0x84]` 初值。
pub const FIELD_84_INIT: u32 = 8;
/// `[+0x17c]` 基 ctor 初值。
pub const BASE_17C_INIT: u32 = 1;

// ─────────────────────────
// 渲染/图标承载
// ─────────────────────────

/// 渲染格（CSimpleRender＋显式输入读数面）。
///
/// [`height`]＝vt+0x1c getter、[`width_measure`]＝`FUN_6f0c0580` 测宽（两体
/// 执行台为替身桩、逐式未转录——显式输入）；[`width`]＝`FUN_6f0bd960` 写面
/// （派生 ctor 三连 0.21 承载）。
#[derive(Debug, Clone, PartialEq)]
pub struct RenderCell {
    /// CSimpleRender 实体（缓冲/TextLength/容量/引用/色——见
    /// [`simple_render`]）。
    pub render: SimpleRender,
    /// vt+0x1c 高度 getter 读数（显式输入）。
    pub height: f32,
    /// 测宽体读数（显式输入）。
    pub width_measure: f32,
    /// 宽 setter 写面（`FUN_6f0bd960`）。
    pub width: f32,
}

impl RenderCell {
    /// 合成格（emu rig 形：cap+1 缓冲、指定高/测宽）。
    pub fn synthetic(height: f32, width_measure: f32, cap: u32) -> Self {
        Self {
            render: SimpleRender::with_buffer(cap, 0),
            height,
            width_measure,
            width: 0.0,
        }
    }

    /// 写站直通（返回 [`simple_render::WriteTextRecord`]）。
    pub fn write_text(&mut self, src: Option<&[u8]>) -> simple_render::WriteTextRecord {
        self.render.write_text(src)
    }

    /// 缓冲有效串。
    pub fn text(&self) -> Option<&[u8]> {
        self.render.text()
    }
}

/// 图标格（`[icon+0x14]`＝皮肤序缓存，ctor −1）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IconCell {
    /// 皮肤序缓存（−1＝未定）。
    pub skin_seq: i32,
}

impl Default for IconCell {
    fn default() -> Self {
        Self { skin_seq: -1 }
    }
}

/// 子对象格（`[+0x150]`；0x160B，flag 参≠0 才建）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChildCell {
    /// 子对象高（getter 未钉——显式输入；向量缺席＝0 承载）。
    pub height: f32,
}

// ─────────────────────────
// 背景描述体（E-0333 增补（HUD-EV5）§E：FUN_6f0c30a0 实例面）
// ─────────────────────────

/// bg 描述体 sstr 槽1（边名）偏移 `[bg+0x14]`。
pub const BG_SSTR_BORDER_OFF: usize = 0x14;
/// bg 描述体 sstr 槽2（底名）偏移 `[bg+0x20]`。
pub const BG_SSTR_BACKGROUND_OFF: usize = 0x20;
/// bg 描述体 alpha 偏移 `[bg+0x2c]`。
pub const BG_ALPHA_OFF: usize = 0x2c;
/// bg 描述体旗偏移 `[bg+0x30]`。
pub const BG_FLAG_OFF: usize = 0x30;
/// bg 描述体比例偏移 `[bg+0x38]`。
pub const BG_SCALE_OFF: usize = 0x38;
/// bg 描述体四角内缩基偏移 `[bg+0x40..+0x4c]`（4×dword）。
pub const BG_INSETS_OFF: usize = 0x40;
/// bg 附着体 `FUN_6f0b9e10`（14 条：`FUN_6f0c3650` 附着＋`[tip+0xcc]=bg`）。
pub const BG_ATTACH_VA: u32 = 0x6f0b_9e10;
/// ctor 缺省比例位型 0x3ccccccd＝0.025（`FUN_6f0c30a0` 站 `0x6f0c3166`）。
pub const BG_SCALE_CTOR_BITS: u32 = 0x3ccc_cccd;

/// ToolTipBorder 背景描述体实例面（`FUN_6f0c30a0` ctor 60 条＋基 ctor
/// `FUN_6f384770` 调用侧覆写终值形；E-0333 增补（HUD-EV5）§E）。九宫通用形
/// ＝E-0223④ 实例化：EdgeFile 8 等分条／边片宽高＝`scale`（BackgroundSize
/// 0.01）／背景中块＝四角内缩矩形／双边名 `ToolTipBorder`·
/// `ToolTipBackground`。
#[derive(Debug, Clone, PartialEq)]
pub struct TooltipBg {
    /// sstr 槽1 边名（`[+0x14]`，`FUN_6f051310` intern→vt 0x6f9566c4）。
    pub border_name: String,
    /// sstr 槽2 底名（`[+0x20]`，同 intern 面）。
    pub background_name: String,
    /// `[+0x2c]` alpha（ctor 清零→调用侧 0xff）。
    pub alpha: u32,
    /// `[+0x30]` 旗（ctor 清零→调用侧 1）。
    pub flag: u32,
    /// `[+0x38]` 比例（ctor 缺省 0.025→**调用侧覆写 0.01 终值**——两值并存
    /// 如实登记：EV3 摘要句「+0x38=0.01」＝覆写后终值）。
    pub scale: f32,
    /// `[+0x40..+0x4c]` 四角内缩（ctor 清零→调用侧 0.0019×4；地址序
    /// `[+0x40,+0x44,+0x48,+0x4c]`——四值相等，语义序〔左上右下〕映射未钉
    /// ＝无观察差）。
    pub corner_insets: [f32; 4],
}

impl TooltipBg {
    /// ctor 缺省面（`FUN_6f0c30a0`：双 sstr 槽 intern＋`+0x38` 缺省
    /// 0.025＋`+0x2c/+0x30/+0x3c..+0x4c` 清零）。
    pub fn ctor(border_name: &str, background_name: &str) -> Self {
        TooltipBg {
            border_name: border_name.to_string(),
            background_name: background_name.to_string(),
            alpha: 0,
            flag: 0,
            scale: f32::from_bits(BG_SCALE_CTOR_BITS),
            corner_insets: [0.0; 4],
        }
    }

    /// 调用侧覆写终值面（基 ctor `FUN_6f384770` 建帧链站序
    /// `0x6f38483e..0x6f384871`：alpha 0xff→旗 1→比例 0.01→四角
    /// 0.0019×4）→附着体 [`BG_ATTACH_VA`]→`[tip+0xcc]`。
    pub fn install_call_site_overrides(&mut self) {
        self.alpha = BG_ALPHA;
        self.flag = 1;
        self.scale = BG_SCALE;
        self.corner_insets = [f32::from_bits(BG_CORNER_BITS); 4];
    }
}

/// CToolTipWar3 帧本体（字段面＝Q3 槽表；ctor 面 [`TipFrame::construct`]）。
#[derive(Debug, Clone, PartialEq)]
pub struct TipFrame {
    /// 渲染1（ToolTipName 白 0xffffffff；锚 slot0 rel=tip id0 x=0.005
    /// y=−0.005）。
    pub render1: RenderCell,
    /// 渲染2（ToolTipDesc 灰 0xff919090；锚 slot0 rel=渲染1 id6 y=−0.005）。
    pub render2: RenderCell,
    /// 渲染3（白；锚 slot0 rel=渲染2 id6 y=−0.005；初值 `" "`）。
    pub render3: RenderCell,
    /// 成本渲染 ×4（ToolTipCost 金 0xfffed312）。
    pub costs: [RenderCell; 4],
    /// 图标 ×4（0xe8B；皮肤序 −1）。
    pub icons: [IconCell; 4],
    /// ctor 旗 ×4（=4）。
    pub flag4: [u32; 4],
    /// 成本旗 ×4（=0）。
    pub cost_flags: [u32; 4],
    /// 行2 旗 `[+0x174]`。
    pub name_flag: u32,
    /// 脏位 `[+0x178]`。
    pub dirty: u32,
    /// 基 ctor `[+0x17c]`（=1）。
    pub base_17c: u32,
    /// 行3 旗 `[+0x184]`。
    pub utip_flag: u32,
    /// 父帧 `[+0x124]`。
    pub parent: u32,
    /// 子对象 `[+0x150]`（flag 参≠0 ⇒ 在场）。
    pub child: Option<ChildCell>,
    /// 显隐位 `[+0x90]`（ctor=0）。
    pub show_flag: u32,
    /// 自身 `[+0x94]`（ctor=0）。
    pub self_94: u32,
    /// `[+0x84]`（=8）。
    pub field_84: u32,
    /// 帧宽（`FUN_6f0bd960` 写面；ctor 0.21）。
    pub width: f32,
    /// 帧高（`FUN_6f0bd7c0` 写面）。
    pub height: f32,
    /// 背景 `[+0xcc]`（0x34B ctor 产物在场旗）。
    pub bg_present: bool,
    /// 背景描述体实例面（ctor＋调用侧覆写终值形——[`TooltipBg`]；`bg_present`
    /// ＝`[+0xcc]≠0` 读面、本字段＝实例数据面〔E-0333 增补（HUD-EV5）§E〕）。
    pub bg: Option<TooltipBg>,
    /// ctor 锚记录（基/派生 ctor 施加的锚序——静态钉级测试对钉）。
    pub ctor_anchors: Vec<CtorAnchor>,
}

/// ctor 锚记录（静态钉级：`(目标, slot, rel, id, x, y, inv)`；rel 以名承载）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CtorAnchor {
    /// 目标（"tip"/"render1"/"render2"/"render3"/"cost_i"/"icon_i"/"child"）。
    pub target: &'static str,
    /// slot。
    pub slot: usize,
    /// rel（"tip"/"render1"/"render2"/"prev_cost"）。
    pub rel: &'static str,
    /// id。
    pub id: usize,
    /// x。
    pub x: u32,
    /// y（位型）。
    pub y_bits: u32,
    /// inv。
    pub inv: u32,
}

impl TipFrame {
    /// 惰取 ctor 面（`FUN_6f34f8b0` 路径：alloc 0x188B → 派生 ctor → 锚）。
    /// 返回（帧, ctor op 序——静态钉级测试对钉）。`parent`＝基 ctor
    /// `[+0x124]`；`flag_param`≠0 ⇒ 子对象 0x160B 在场。
    pub fn construct(parent: u32, flag_param: u32) -> (Self, Vec<&'static str>) {
        let mut ops: Vec<&'static str> = Vec::new();
        ops.push("base_ctor");
        ops.push("derived_ctor");
        // 基 ctor：+0x174/178=0、+0x17c=1、+0x90=0、+0x84=8、旗族。
        let mut frame = Self {
            render1: RenderCell {
                render: SimpleRender::new(),
                height: 0.0,
                width_measure: 0.0,
                width: 0.0,
            },
            render2: RenderCell {
                render: SimpleRender::new(),
                height: 0.0,
                width_measure: 0.0,
                width: CTOR_WIDTH,
            },
            render3: RenderCell {
                render: SimpleRender::new(),
                height: 0.0,
                width_measure: 0.0,
                width: CTOR_WIDTH,
            },
            costs: std::array::from_fn(|_| RenderCell {
                render: SimpleRender::new(),
                height: 0.0,
                width_measure: 0.0,
                width: 0.0,
            }),
            icons: std::array::from_fn(|_| IconCell::default()),
            flag4: [FLAG4_INIT; 4],
            cost_flags: [COST_FLAG_INIT; 4],
            name_flag: 0,
            dirty: 0,
            // 基 ctor 置 +0x17c=1（BASE_17C_INIT），派生 ctor 清 0（E-0333
            // 增补 Q3：派生＝基构＋[tip]=vt＋[+0x184]/[+0x17c]=0）——终值 0。
            base_17c: 0,
            utip_flag: 0,
            parent,
            child: None,
            show_flag: 0,
            self_94: 0,
            field_84: FIELD_84_INIT,
            width: CTOR_WIDTH,
            height: 0.0,
            bg_present: true,
            bg: None,
            ctor_anchors: Vec::new(),
        };
        // 背景 0x34B（ToolTipBorder/ToolTipBackground→[bg+0x14]/[+0x20]，
        // alpha 0xff、+0x38=0.01、角值×4）→[+0xcc]。实例面＝ctor 缺省
        // （+0x38=0.025）→调用侧覆写终值（E-0333 增补（HUD-EV5）§E）。
        let mut bg = TooltipBg::ctor(BG_BORDER_NAME, BG_NAME);
        bg.install_call_site_overrides();
        frame.bg = Some(bg);
        ops.push("background_0x34B");
        // 渲染1（ToolTipName 白；锚 slot0 rel=tip id0 x=0.005 y=−0.005）。
        frame.render1.render.set_colour(COLOUR_WHITE);
        frame.ctor_anchors.push(CtorAnchor {
            target: "render1",
            slot: 0,
            rel: "tip",
            id: 0,
            x: RENDER1_ANCHOR_X.to_bits(),
            y_bits: LINE_ANCHOR_Y.to_bits(),
            inv: 1,
        });
        ops.push("render1");
        // 渲染2（ToolTipDesc 灰；锚 slot0 rel=渲染1 id6 y=−0.005）。
        frame.render2.render.set_colour(COLOUR_GREY);
        frame.ctor_anchors.push(CtorAnchor {
            target: "render2",
            slot: 0,
            rel: "render1",
            id: 6,
            x: 0,
            y_bits: LINE_ANCHOR_Y.to_bits(),
            inv: 1,
        });
        ops.push("render2");
        // 循环 i=0..3：成本渲染（金）＋图标（皮肤序 −1）＋旗族。ctor 锚链六站
        // 全量（E-0333 增补（HUD-EV5）§E static §2E）：icon i==0 (slot0,rel=
        // 渲染1,id6,0,−0.004)／icon i>0 (slot3,rel=成本渲染[i−1],id5,
        // 0.00625,0)／成本渲染[i] (slot3,rel=icon[i],id5,0.003125,0)。
        for i in 0..4usize {
            frame.costs[i].render.set_colour(COLOUR_GOLD);
            if i == 0 {
                frame.ctor_anchors.push(CtorAnchor {
                    target: "icon_0",
                    slot: 0,
                    rel: "render1",
                    id: 6,
                    x: 0,
                    y_bits: ICON0_ANCHOR_Y_BITS,
                    inv: 1,
                });
            } else {
                frame.ctor_anchors.push(CtorAnchor {
                    target: "icon_i",
                    slot: 3,
                    rel: "prev_cost",
                    id: 5,
                    x: ICON_STEP_X.to_bits(),
                    y_bits: 0,
                    inv: 1,
                });
            }
            frame.ctor_anchors.push(CtorAnchor {
                target: "cost_render_i",
                slot: 3,
                rel: "icon_i",
                id: 5,
                x: COST_ANCHOR_X.to_bits(),
                y_bits: 0,
                inv: 1,
            });
            ops.push("cost_render_i");
            ops.push("icon_i");
        }
        // 渲染3（白；锚 slot0 rel=渲染2 id6 y=−0.005）＋初值 " "＋宽 0.21。
        frame.render3.render.set_colour(COLOUR_WHITE);
        frame.ctor_anchors.push(CtorAnchor {
            target: "render3",
            slot: 0,
            rel: "render2",
            id: 6,
            x: 0,
            y_bits: LINE_ANCHOR_Y.to_bits(),
            inv: 1,
        });
        let init_rec = frame.render3.write_text(Some(RENDER3_INIT.as_bytes()));
        debug_assert_eq!(init_rec.interned, true, "ctor 空缓冲 ⇒ intern 拷贝");
        let _ = init_rec;
        ops.push("render3_init_space");
        ops.push("width_0.21_x3");
        // flag 参≠0 ⇒ 子对象 0x160B（锚 slot6 rel=tip id6）＋[+0x90]=0＋vt+0x64 隐。
        if flag_param != 0 {
            frame.child = Some(ChildCell { height: 0.0 });
            frame.ctor_anchors.push(CtorAnchor {
                target: "child",
                slot: CHILD_ANCHOR.0,
                rel: "tip",
                id: CHILD_ANCHOR.1,
                x: CHILD_ANCHOR_X_BITS,
                y_bits: CHILD_ANCHOR_Y.to_bits(),
                inv: 1,
            });
            ops.push("child_0x160B");
            ops.push("vt+0x64_hide");
        }
        (frame, ops)
    }

    /// vt+0x74 盖记录 `FUN_6f3b4470`：盖≠0 ⇒ `[+0x124]=盖、[+0x178]=1`；
    /// 盖=0 ⇒ 两字段不动。返回是否写入。
    pub fn cover_set(&mut self, cover: u32) -> bool {
        if cover != 0 {
            self.parent = cover;
            self.dirty = 1;
            true
        } else {
            false
        }
    }

    /// vt+0x78 清行3旗（`FUN_6f38f800`）：`[+0x184]=0`。
    pub fn prep(&mut self) {
        self.utip_flag = 0;
    }

    /// 行集核 `FUN_6f3b3de0(tip, 行1, 行2, 成本1, 成本2, 成本3, prep旗, 尾参)`
    /// （第 6/7 栈参＝prep 旗/尾参；成本三值＝第 2..4 参）。op 序追加 `out`。
    ///
    /// 行1 NULL ⇒ 全跳（零记录）；prep 旗≠0 ⇒ vt+0x78（包装路恒 0）；行2
    /// 空 ⇒ 不写、旗不动（V4——旗为 0 初值时不可区分「清零写」与「不动」，
    /// 按「空则不写」承载）；成本 k 非零 ⇒ `"%d"` 格式化写 `[+0x130+4(k−1)]`
    /// ＋旗 `[+0x164+4k]=1`；尾调 vt+0x6c。
    pub fn row_core(
        &mut self,
        line1: Option<&[u8]>,
        line2: Option<&[u8]>,
        costs: [i32; 3],
        prep_flag: u32,
        tail: u32,
        out: &mut Vec<RowOp>,
    ) {
        let Some(l1) = line1 else {
            return; // 行1 NULL ⇒ 全跳
        };
        if prep_flag != 0 {
            out.push(RowOp::VtPrep);
            self.prep();
        }
        out.push(RowOp::Write(Render1, self.render1.write_text(Some(l1))));
        match line2 {
            Some(l2) if !l2.is_empty() => {
                let rec = self.render2.write_text(Some(l2));
                self.name_flag = 1;
                out.push(RowOp::Write(Render2, rec));
                out.push(RowOp::Flag(NAME_FLAG_OFF, 1));
            }
            _ => out.push(RowOp::SkipLine2),
        }
        for k in 1..=3usize {
            let c = costs[k - 1];
            if c != 0 {
                let text = c.to_string(); // wsprintf "%d"
                let rec = self.costs[k - 1].write_text(Some(text.as_bytes()));
                self.cost_flags[k] = 1; // 旗槽＝+0x164+4k（+1 偏移写方）
                out.push(RowOp::WriteCost(k - 1, rec));
                out.push(RowOp::Flag(COST_FLAG_OFF + 4 * k, 1));
            }
        }
        self.final_layout(tail, out); // 尾调 vt+0x6c(尾参)
    }

    /// 行集包装 `FUN_6f3b3f40(tip, 行1, 行2, 行3, 成本1, 成本2, 成本3, 尾参)`。
    /// 行1 NULL ⇒ 全链零记录（V3）；vt+0x78 恰一次；行3 非空 ⇒ 写渲染3＋
    /// `[+0x184]=1`；尾调核 **(行1, 行2, 成本1, 成本2, 0, 0, 尾参)**——自身
    /// 成本3 参不转发、prep 旗恒 0（字节钉站面）。
    pub fn row_set(
        &mut self,
        line1: Option<&[u8]>,
        line2: Option<&[u8]>,
        line3: Option<&[u8]>,
        costs: [i32; 3],
        tail: u32,
        out: &mut Vec<RowOp>,
    ) {
        if line1.is_none() {
            return; // 行1 NULL ⇒ 全链零记录（V3：vt 调用/写站/显隐全无）
        }
        out.push(RowOp::VtPrep);
        self.prep(); // vt+0x78 恰一次；[+0x184]=0
        match line3 {
            Some(l3) if !l3.is_empty() => {
                let rec = self.render3.write_text(Some(l3));
                self.utip_flag = 1;
                out.push(RowOp::Write(Render3, rec));
                out.push(RowOp::Flag(UTIP_FLAG_OFF, 1));
            }
            // 行3 空串门＝行2 同形承载（V4 只向量了行2 面——注记）。
            _ => out.push(RowOp::SkipLine3),
        }
        // FUN_6f3b3de0(tip, 行1, 行2, 成本1, 成本2, 0, 0, 尾参)
        self.row_core(line1, line2, [costs[0], costs[1], 0], 0, tail, out);
    }

    /// 终局布局 `vt+0x6c`＝`FUN_6f3bc700(tip, 尾参)`（op 序追加 `out`；返回
    /// shown 对数）。
    pub fn final_layout(&mut self, tail: u32, out: &mut Vec<RowOp>) -> usize {
        // 子对象按尾参显/隐（FUN_6f3a9190/6f399fd0——向量缺席，child 缺席＝
        // 无记录；在场 ⇒ 记显/隐 op，高度项按 getter 显式输入）。
        if self.child.is_some() {
            out.push(if tail != 0 {
                RowOp::ChildShow
            } else {
                RowOp::ChildHide
            });
        }
        // 显示环 i=0..3：旗==0 ⇒ 跳过且游标不推进；≠0 ⇒ 按当前游标成对消耗。
        let mut cursor = 0usize;
        for i in 0..4usize {
            if self.cost_flags[i] == 0 {
                continue;
            }
            let name = ICON_NAMES[cursor];
            if self.icons[cursor].skin_seq != cursor as i32 {
                self.icons[cursor].skin_seq = cursor as i32;
                out.push(RowOp::IconTexture(cursor, name));
            }
            out.push(RowOp::Show(ShownKind::Icon(cursor)));
            out.push(RowOp::Show(ShownKind::CostRender(cursor)));
            cursor += 1;
        }
        let shown = cursor;
        // 隐藏环自 shown 起：每对图标先、渲染后。
        for j in shown..4usize {
            out.push(RowOp::Hide(ShownKind::Icon(j)));
            out.push(RowOp::Hide(ShownKind::CostRender(j)));
        }
        // 渲染2 重锚（shown≠0 ⇒ rel=图标0，否则渲染1）＋显。
        let rel2 = if shown != 0 { Rel::Icon0 } else { Rel::Render1 };
        out.push(RowOp::Anchor {
            target: AnchorTarget::Render2,
            slot: 0,
            rel: rel2,
            id: 6,
            x: 0.0,
            y: LINE_ANCHOR_Y,
            inv: 1,
        });
        out.push(RowOp::Show(ShownKind::Render2));
        // 渲染3 重锚（[+0x174]≠0 ⇒ rel=渲染2，否则 shown≠0 ⇒ 图标0，否则
        // 渲染1）＋显。slot/x/y/inv 未被向量钉——按 ctor 形状承载（注记）。
        let rel3 = if self.name_flag != 0 {
            Rel::Render2
        } else if shown != 0 {
            Rel::Icon0
        } else {
            Rel::Render1
        };
        out.push(RowOp::Anchor {
            target: AnchorTarget::Render3,
            slot: 0,
            rel: rel3,
            id: 6,
            x: 0.0,
            y: LINE_ANCHOR_Y,
            inv: 1,
        });
        out.push(RowOp::Show(ShownKind::Render3));
        // 宽＝max(测宽(渲染1), 0.20999999344348907)+0.01（f32 逐步舍入）。
        let w = self.render1.width_measure.max(MIN_WIDTH) + PADDING;
        self.width = w;
        out.push(RowOp::SetWidth(w.to_bits()));
        // 高＝渲染1 高＋(shown≠0?成本行高:0)＋子对象高＋(行2?渲染2 高+0.005:0)
        // ＋(行3?渲染3 高+0.005:0)+0.01（f32 逐步舍入；子项先各自舍入再加）。
        let rowh = if shown != 0 { COST_ROW_HEIGHT } else { 0.0 };
        let childh = self.child.map(|c| c.height).unwrap_or(0.0);
        let mut h = self.render1.height + rowh;
        h += childh;
        if self.name_flag != 0 {
            h += self.render2.height + ROW_GAP;
        }
        if self.utip_flag != 0 {
            h += self.render3.height + ROW_GAP;
        }
        h += PADDING;
        self.height = h;
        out.push(RowOp::SetHeight(h.to_bits()));
        self.dirty = 1;
        out.push(RowOp::Flag(DIRTY_OFF, 1));
        shown
    }

    /// 显门 `vt+0x68`＝`FUN_6f0ba100`：`[+0x90]≠0 ∧ 父[+0x94]≠0 ∧ 自身
    /// [+0x94]==0`。`parent_94`＝父帧 +0x94 读数（显式输入）。
    pub fn show_gate(&self, parent_94: u32) -> bool {
        self.show_flag != 0 && parent_94 != 0 && self.self_94 == 0
    }

    /// 隐门 `vt+0x64`＝`FUN_6f0b96b0`：`[+0x94]≠0`。
    pub fn hide_gate(&self) -> bool {
        self.self_94 != 0
    }
}

// ─────────────────────────
// op 记录面
// ─────────────────────────

/// 写站目标名（op 记录用）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderSel {
    /// 渲染1（+0x128）。
    Render1,
    /// 渲染2（+0x12c）。
    Render2,
    /// 渲染3（+0x180）。
    Render3,
}

use RenderSel::{Render1, Render2, Render3};

/// 重锚 rel 名（终局布局）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rel {
    /// 渲染1。
    Render1,
    /// 渲染2。
    Render2,
    /// 图标0。
    Icon0,
}

/// 重锚目标。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnchorTarget {
    /// 渲染2。
    Render2,
    /// 渲染3。
    Render3,
}

/// 显/隐对象。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShownKind {
    /// 图标 i。
    Icon(usize),
    /// 成本渲染 i。
    CostRender(usize),
    /// 渲染2（尾段重锚后显）。
    Render2,
    /// 渲染3（尾段重锚后显）。
    Render3,
}

/// 行集链/终局布局 op（序＝指令序；测试对 emu §2 向量）。
#[derive(Debug, Clone, PartialEq)]
pub enum RowOp {
    /// vt+0x78（包装入口恰一次／核 prep 旗路）。
    VtPrep,
    /// 三渲染写站（渲染名＋写站记录）。
    Write(RenderSel, simple_render::WriteTextRecord),
    /// 成本渲染写站（k−1 槽＋写站记录）。
    WriteCost(usize, simple_render::WriteTextRecord),
    /// 行2 空 ⇒ 不写不置旗（V4）。
    SkipLine2,
    /// 行3 空 ⇒ 不写不置旗（行2 同形承载——向量缺席注记）。
    SkipLine3,
    /// 旗写（槽偏移, 值）。
    Flag(usize, u32),
    /// 图标纹理写（游标位＋名表名）。
    IconTexture(usize, &'static str),
    /// 显（`FUN_6f0bfa70`）。
    Show(ShownKind),
    /// 隐（`FUN_6f0bf8d0`）。
    Hide(ShownKind),
    /// 重锚（`FUN_6f0bd8a0` 六参）。
    Anchor {
        /// 目标。
        target: AnchorTarget,
        /// slot。
        slot: usize,
        /// rel。
        rel: Rel,
        /// id。
        id: usize,
        /// x。
        x: f32,
        /// y。
        y: f32,
        /// inv。
        inv: u32,
    },
    /// 宽 setter（位型）。
    SetWidth(u32),
    /// 高 setter（位型）。
    SetHeight(u32),
    /// 子对象显（尾参≠0；`FUN_6f3a9190`）。
    ChildShow,
    /// 子对象隐（`FUN_6f399fd0`）。
    ChildHide,
}

// ─────────────────────────
// 处理器四门（V6）
// ─────────────────────────

/// 处理器环境（四门输入面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HandlerEnv {
    /// 观察者门 `FUN_6f350ac0()` 读数（≠0 ⇒ 全静）。
    pub observer: u32,
    /// 偏好 0x2a 开。
    pub pref_on: bool,
    /// 惰取 `FUN_6f34f8b0` 结果（None＝空 ⇒ 静）。
    pub tip_present: bool,
    /// 资源条悬停旗 `[bar+0x158]`／盖 `[bar+0x15c]`。
    pub bar_hover: (i32, u32),
}

/// 处理器 op（V6 记录面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandlerOp {
    /// 路由构建体 `FUN_6f3ac2c0(bar, [evt+0xc])`（事件 `[+8]==5`）。
    RouteBuild {
        /// 资源条。
        bar: u32,
        /// 盖。
        cover: u32,
    },
    /// 离开：`[tip+0x90]=0`＋`vt+0x64` 恰一次＋条两槽清零＋不路由。
    LeaveHide,
}

/// 处理器 `FUN_6f3a7400(ecx=资源条, 事件)` 四门（V6；`frame`＝惰取命中的
/// tooltip 帧——调用方经 [`TipFrame`] 持有；`tip_present`=false 时 frame 不
/// 读）。返回 op 序与更新后的条悬停槽。
pub fn handle(
    bar: u32,
    evt_code: u32,
    evt_cover: u32,
    env: &mut HandlerEnv,
    frame: Option<&mut TipFrame>,
) -> Vec<HandlerOp> {
    if env.observer != 0 {
        return Vec::new(); // 观察者门≠0 ⇒ 全静（V6）
    }
    if !env.pref_on {
        return Vec::new(); // 偏好 0x2a 关 ⇒ 全静（V6）
    }
    if !env.tip_present {
        return Vec::new(); // 惰取空 ⇒ 静
    }
    if evt_code == 5 {
        return vec![HandlerOp::RouteBuild {
            bar,
            cover: evt_cover,
        }];
    }
    if let Some(tip) = frame {
        tip.show_flag = 0; // [tip+0x90]=0
    }
    // vt+0x64 恰一次（LeaveHide 记录面）；不路由构建体。
    env.bar_hover = (0, 0); // [bar+0x158]=0、[bar+0x15c]=0
    vec![HandlerOp::LeaveHide]
}

// ─────────────────────────
// 惰取（静态钉级）
// ─────────────────────────

/// CGameUI 面（惰取输入）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CGameUIFace {
    /// `[CGameUI+0x1cc]`（None＝空槽）。
    pub tip_slot: Option<u32>,
    /// `[CGameUI+0x428]`（锚 rel）。
    pub anchor_rel: u32,
}

/// 惰取 `FUN_6f34f8b0` 缺席路：`[CGameUI+0x1cc]` 空 ⇒ alloc 0x188B（行
/// 0x18f6）→派生 ctor→存槽→锚（slot8↔[CGameUI+0x428] slot8、y=0.1625）。
/// 槽非零（命中路）⇒ `None`——引擎即返既存帧（零 ctor），调用方持原帧。
pub fn lazy_get(
    cgameui: &mut CGameUIFace,
    parent: u32,
    flag_param: u32,
) -> Option<(TipFrame, Vec<&'static str>)> {
    if cgameui.tip_slot.is_some() {
        return None; // 命中路：零 ctor（引擎返既存帧）
    }
    let (mut frame, mut ops) = TipFrame::construct(parent, flag_param);
    ops.insert(0, "alloc_0x188B_line_0x18f6");
    cgameui.tip_slot = Some(1); // [CGameUI+0x1cc]=tip（值面不建模，在场旗承载）
    frame.ctor_anchors.push(CtorAnchor {
        target: "tip",
        slot: LAZY_ANCHOR.0,
        rel: "cgameui_0x428",
        id: LAZY_ANCHOR.1,
        x: LAZY_ANCHOR.2.to_bits(),
        y_bits: LAZY_ANCHOR_Y.to_bits(),
        inv: LAZY_ANCHOR.3,
    });
    ops.push("anchor_slot8_y0.1625");
    Some((frame, ops))
}

// ─────────────────────────
// 构建体行集回放（HUD-W2 衔接）
// ─────────────────────────

/// [`super::tooltip::build`] 产出的行集进本帧（**接构建体不接屏上**）：
/// `VtEnter`→[`TipFrame::cover_set`]；`LineSet`→[`TipFrame::row_set`]（7 栈参
/// 后四字＝成本1..3＋尾参）；`TipShow`→`[+0x90]=1`；`HoverArm`→条两槽；其余
/// op（`VtTail`＝vt+0x68，本链不经 emu——调用方担）只记录不执行。返回行集
/// op 序（[`RowOp`]）。
pub fn replay_build(
    ops: &[TooltipOp],
    frame: &mut TipFrame,
    bar_hover: &mut (i32, u32),
) -> Vec<RowOp> {
    let mut rows = Vec::new();
    for op in ops {
        match op {
            TooltipOp::VtEnter(_tip, cover) => {
                frame.cover_set(*cover);
            }
            TooltipOp::LineSet(_tip, lines, costs_tail) => {
                let costs = [
                    costs_tail[0] as i32,
                    costs_tail[1] as i32,
                    costs_tail[2] as i32,
                ];
                frame.row_set(
                    lines[0].as_deref().map(str::as_bytes),
                    lines[1].as_deref().map(str::as_bytes),
                    lines[2].as_deref().map(str::as_bytes),
                    costs,
                    costs_tail[3],
                    &mut rows,
                );
            }
            TooltipOp::TipShow(_tip) => frame.show_flag = 1,
            TooltipOp::VtTail(_tip) => {} // vt+0x68：本链未经 emu——调用方担
            TooltipOp::HoverArm(_bar, cover) => *bar_hover = (1, *cover),
        }
    }
    rows
}
