//! 资源条建帧契约（`FUN_6f397b60` 建帧体＋ctor `FUN_6f383c30` 前置＋FPS/内存
//! 两文本帧——E-0333 增补（HUD-EV3）Q2 消费；HUD-W3 纯消费写码窗，
//! 2026-12-06；零 REA job、零 War3.exe）。
//!
//! 证据档位＝**整函数钉转录档**（285 条钉 sha16 `f546c76b16b47a7b`＋ctor 62
//! 条＋FPS 56 条／mem 78 条；测试标「静态钉级」）。契约值逐项对
//! `evidence/summaries/e0333d-hud-ev3-static.txt` §1（整函数钉）／§2（站位
//! 引证）／§3（串）／§4（浮点）／§7（ResourceBar.fdf 语料）机械解析钉定；
//! 四帧名与锚值取自语料钉（static §7 子串＋sha16 `88a62703a9a8a023` 语料档
//! 声明序——`String` 语句不在产品 FDF 解析面内＝**已取证未消费**登记）。
//!
//! - **ctor 前置** `FUN_6f383c30`：+0x150=0xc（[`super::chain::CTOR_SLOT`]）、
//!   +0x154/158/15c/160=0 → alloc 0x10B（CResourceBar.cpp:0xdf）→
//!   `FUN_6f383d10(handler, bar)` → `[bar+0x160]=handler`（**全条唯一悬停
//!   处理器**；换装时旧值 dec→0 调 vt[0]——写站面，计数体沿留）。
//! - **四盖 i=0..3**：`FUN_6f0c8ef0(名,0)` 按名解析四 String 文本帧（帧名串
//!   dword 引用各恰 1，全在建帧体）→`[bar+0x124+4i]`；alloc 0x130B
//!   （CResourceBar.cpp:0x108/0x116/0x124/0x132）→`FUN_6f383d30`（vt
//!   `0x6f993dc8`、+0x124/128/12c=0、兴趣位 `FUN_6f0b95d0(2,−1)`）→
//!   `[bar+0x134+4i]`；盖几何＝高 `FUN_6f0bd7c0(0.01875)`＋宽
//!   `FUN_6f0bd960(0.071875)`＋锚 `FUN_6f0bd8a0(盖, slot=2, rel=文本帧 i,
//!   id=2, 0, 0, 1)`；绑定 `FUN_6f3b4720(盖, 5, 6, [bar+0x160])`（E8 恰 4 站
//!   全在建帧体）。**盖＝可点区域（带几何＋悬停处理器引用），四 String 文本
//!   帧＝文字承载（FDF 布局 Anchor TOPRIGHT）**。
//! - **FPS/mem 文本帧**：`[bar+0x144]=0`（布防旗清零；armed 写方＝增补未决
//!   ⑥沿留）；alloc 0xc4B（行 0x141/0x14c）→`FUN_6f0bfb10(render, bar, 2, 1)`
//!   （＝[`crate::game_hud::simple_render::CTOR_VA`]）→`[bar+0x148]`／
//!   `[bar+0x14c]`；字体 `FUN_6f324ad0("MasterFont",0)`＋0.01→`FUN_6f0c0b40`；
//!   高 0.015625；色 `0xc0ffff40`（`FUN_6f0bfa30`）；锚 slot0 rel=bar id2——
//!   FPS x=−0.4169999957084656／mem x=−0.36125001311302185，y=−0.0625。
//! - **两站接收者落点**（K3 对合）：FPS 站 `FUN_6f3b0bc0` 两臂写站接收者＝
//!   `[bar+0x148]`（首调臂写空串 @`0x6f950d90`＋记 tick `0x6fbe6e4c`；刷新臂
//!   `wsprintf(buf, " FPS: %-4.1f"@0x6f994008, FUN_6f0e3510(7) 计数/100.0f@
//!   0x6f9517b8)`，节流 0x2710/0xfa）；mem 站 `FUN_6f3b18e0` 接收者＝
//!   `[bar+0x14c]`。**两站正文只有概述级转录**（56／78 条未逐句入档）——逐
//!   句沿留登记（已取证未消费清单）。
//!
//! **屏上发射不在本契约**（登记不造帧——String 帧矩形/盖命中测试/字形 quad
//! 入口清单见 e0333.md 消费注记三；该清单已由 HUD-W5 消费＝
//! [`crate::game_hud::emission`]——`FDF_ANCHORS`/盖几何/绑定常数与本契约的
//! FPS/mem 锚均为其发射面输入）。[`super::chain::BindOp::FpsText`]/
//! [`super::chain::BindOp::MemText`] 自本增补起带接收者落点字段。
//!
//! 验收＝`tests/battle_hud_e0333c.rs`（static §1/§2/§3/§4/§7 机械解析＋
//! Game.dll 字节门＋ResourceBar.fdf 语料档直读）。

use super::chain;
use crate::game_hud::simple_render;

// ─────────────────────────
// ctor 前置（FUN_6f383c30）
// ─────────────────────────

/// ctor `FUN_6f383c30`（62 条钉 sha16 `bd0d01099d51dcf7`）。
pub const CTOR_VA: u32 = 0x6f38_3c30;
/// 基构 `FUN_6f0b8c00`（vt `0x6f993e54`）。
pub const BASE_CTOR_VA: u32 = 0x6f0b_8c00;
/// 基虚表。
pub const BASE_VT: u32 = 0x6f99_3e54;
/// 当前广播槽初值 `[bar+0x150]=0xc`（站 0x6f383c6a；[`chain::CTOR_SLOT`] 同值）。
pub const SLOT_OFF: usize = 0x150;
/// ctor 清零槽（+0x154/158/15c/160；站 0x6f383c99）。
pub const CTOR_ZEROED: [usize; 4] = [0x154, 0x158, 0x15c, 0x160];
/// 悬停处理器槽 `[bar+0x160]`（全条唯一）。
pub const HANDLER_SLOT_OFF: usize = 0x160;
/// 处理器分配块（0x10B；CResourceBar.cpp:0xdf）。
pub const HANDLER_ALLOC: u32 = 0x10b;
/// 处理器分配断言行。
pub const HANDLER_ALLOC_LINE: u32 = 0xdf;
/// 处理器 ctor `FUN_6f383d10(handler, bar)`（＝CResourceBarEventHandler）。
pub const HANDLER_CTOR_VA: u32 = 0x6f38_3d10;

// ─────────────────────────
// 四 String 文本帧（按条内槽序：黄金／木材／维护／食物＝TEXT_FRAME_SLOTS）
// ─────────────────────────

/// 四文本帧槽（站序＝[`super::stations::TEXT_FRAME_OFF`]：0x124/128/12c/130）。
pub const TEXT_FRAME_SLOTS: [usize; 4] = [0x124, 0x128, 0x12c, 0x130];
/// 四帧名串 VA（语料串；dword 引用各恰 1＝建帧体站）。
pub const TEXT_FRAME_NAME_VA: [u32; 4] = [
    0x6f99_3f28, // ResourceBarGoldText
    0x6f99_3f3c, // ResourceBarLumberText
    0x6f99_3f54, // ResourceBarUpkeepText
    0x6f99_3f6c, // ResourceBarSupplyText
];
/// 四帧名（按条内槽序；语料钉 static §3）。
pub const TEXT_FRAME_NAMES: [&str; 4] = [
    "ResourceBarGoldText",
    "ResourceBarLumberText",
    "ResourceBarUpkeepText",
    "ResourceBarSupplyText",
];
/// 按名建帧体 `FUN_6f0c8ef0(名, 0)`。
pub const FRAME_BY_NAME_VA: u32 = 0x6f0c_8ef0;

/// 模板 `ResourceBarTextTemplate`：Font "MasterFont"、比例 0.01、TextLength 8。
pub const TEMPLATE_FONT: &str = "MasterFont";
/// 模板字体名串 VA。
pub const TEMPLATE_FONT_VA: u32 = 0x6f97_756c;
/// 模板比例（位型 0x3c23d70a）。
pub const TEMPLATE_SCALE: f32 = 0.01;
/// 模板比例位型。
pub const TEMPLATE_SCALE_BITS: u32 = 0x3c23_d70a;
/// 模板 TextLength（写站 `[+0x94]` 初值）。
pub const TEMPLATE_TEXT_LENGTH: u32 = 8;
/// 模板 Height（语料档 0.01640625）。
pub const TEMPLATE_HEIGHT: f32 = 0.0164_0625;

/// 语料档（ResourceBar.fdf，War3Patch 生效档；sha256 前 16 位 `88a62703a9a8a023`，
/// 1584B）帧面。
pub const FDF_FRAME_NAME: &str = "ResourceBarFrame";
/// 语料档 Frame 宽。
pub const FDF_FRAME_WIDTH: f32 = 0.3382_8125;
/// 语料档 Frame 高。
pub const FDF_FRAME_HEIGHT: f32 = 0.0218;
/// 四帧 FDF 锚：`(槽, x, y)`——TOPRIGHT 点（语料档声明序逐帧对位；
/// static §7 只钉子串，槽↔锚映射＝语料档 sha 钉定面）。
pub const FDF_ANCHORS: [(usize, f32, f32); 4] = [
    (0x124, -0.2648_4375, -0.003_125), // Gold
    (0x128, -0.1781_25, -0.003_125),   // Lumber
    (0x12c, -0.0031_25, -0.003_125),   // Upkeep（单独声明，无 INHERITS）
    (0x130, -0.0914_0625, -0.003_125), // Supply
];
/// 三 INHERITS 帧 FontJustificationH＝JUSTIFYRIGHT；UpkeepText＝JUSTIFYCENTER
/// ＋Width 0.07578125／Height 0.01640625（语料档承载——非 §7 子串钉，登记
/// 「已取证未消费：FDF String 语句解析」，本契约只钉值）。
pub const FDF_UPKEEP_WIDTH: f32 = 0.0757_8125;
/// JUSTIFYCENTER 帧槽（语料档：UpkeepText 独立声明；余三 INHERITS 帧
/// ＝JUSTIFYRIGHT——语料档声明序逐帧对位，屏上发射面（game_hud::emission）
/// 消费。HUD-W5 追加，语料档 sha16 `88a62703a9a8a023` 钉定）。
pub const FDF_JUSTIFY_CENTER_SLOT: usize = 0x12c;
/// 全部四帧无 FontJustificationV 声明（语料档直读）⇒ 垂直对齐＝构造清零面
/// 0＝JUSTIFYTOP（E-0224② 编码 0x175→0）。HUD-W5 追加。
pub const FDF_JUSTIFY_V_UNDECLARED: bool = true;
/// 语料档路径（MPQ 内形态）。
pub const FDF_PATH: &str = "UI\\FrameDef\\UI\\ResourceBar.fdf";
/// 语料档 sha256 前 16 位。
pub const FDF_SHA16: &str = "88a62703a9a8a023";

// ─────────────────────────
// 四盖（[bar+0x134+4i]）
// ─────────────────────────

/// 盖槽（站序＝[`super::stations::COVER_OFF`]）。
pub const COVER_SLOTS: [usize; 4] = [0x134, 0x138, 0x13c, 0x140];
/// 盖分配块 0x130B（CResourceBar.cpp:0x108/0x116/0x124/0x132）。
pub const COVER_ALLOC: u32 = 0x130b;
/// 盖分配断言行（四站）。
pub const COVER_ALLOC_LINES: [u32; 4] = [0x108, 0x116, 0x124, 0x132];
/// 盖 ctor `FUN_6f383d30`（34 条钉）。
pub const COVER_CTOR_VA: u32 = 0x6f38_3d30;
/// 盖虚表。
pub const COVER_VT: u32 = 0x6f99_3dc8;
/// 盖 ctor 清零槽。
pub const COVER_ZEROED: [usize; 3] = [0x124, 0x128, 0x12c];
/// 盖兴趣位 `FUN_6f0b95d0(位, 参)`＝(2, −1)。
pub const COVER_INTEREST: (i32, i32) = (2, -1);
/// 盖高（位型 0x3c99999a）。
pub const COVER_HEIGHT: f32 = 0.01875;
/// 盖高位型。
pub const COVER_HEIGHT_BITS: u32 = 0x3c99_999a;
/// 盖宽（位型 0x3d933333）。
pub const COVER_WIDTH: f32 = 0.071875;
/// 盖宽位型。
pub const COVER_WIDTH_BITS: u32 = 0x3d93_3333;
/// 盖锚 `FUN_6f0bd8a0(盖, slot, rel, id, x, y, inv)`＝(2, 文本帧 i, 2, 0, 0, 1)。
pub const COVER_ANCHOR: (usize, usize, f32, f32, u32) = (2, 2, 0.0, 0.0, 1);
/// 绑定体 `FUN_6f3b4720`（[`super::hover::BIND_VA`] 同值；E8 恰 4 站）。
pub const COVER_BIND_VA: u32 = 0x6f3b_4720;
/// 绑定实参（进入码, 离开码）＝(5, 6)；第三参＝[`HANDLER_SLOT_OFF`] 槽值。
pub const COVER_BIND_ARGS: (u32, u32) = (5, 6);

// ─────────────────────────
// FPS／内存文本帧（[bar+0x148]／[bar+0x14c]）
// ─────────────────────────

/// FPS 渲染对象槽 `[bar+0x148]`（站 0x6f397e95）。
pub const FPS_RENDER_OFF: usize = 0x148;
/// mem 渲染对象槽 `[bar+0x14c]`（站 0x6f397f48）。
pub const MEM_RENDER_OFF: usize = 0x14c;
/// FPS/mem 分配块 0xc4B（行 0x141/0x14c）。
pub const FPS_MEM_ALLOC: u32 = 0xc4b;
/// FPS/mem 分配断言行。
pub const FPS_MEM_ALLOC_LINES: [u32; 2] = [0x141, 0x14c];
/// 帧高（位型 0x3c800000）。
pub const FPS_MEM_HEIGHT: f32 = 0.015_625;
/// 帧高位型。
pub const FPS_MEM_HEIGHT_BITS: u32 = 0x3c80_0000;
/// FPS/mem 色（`FUN_6f0bfa30`；站 0x6f397ed0）。
pub const FPS_MEM_COLOUR: u32 = 0xc0ff_ff40;
/// FPS/mem 锚（slot=0, rel=bar, id=2）——y 共用（位型 0xbd800000）。
pub const FPS_MEM_ANCHOR_Y: f32 = -0.0625;
/// FPS/mem 锚 y 位型。
pub const FPS_MEM_ANCHOR_Y_BITS: u32 = 0xbd80_0000;
/// FPS 锚 x（位型 0xbed58106）。
pub const FPS_ANCHOR_X: f32 = -0.417;
/// FPS 锚 x 位型。
pub const FPS_ANCHOR_X_BITS: u32 = 0xbed5_8106;
/// mem 锚 x（位型 0xbeb8f5c3）。
pub const MEM_ANCHOR_X: f32 = -0.36125;
/// mem 锚 x 位型。
pub const MEM_ANCHOR_X_BITS: u32 = 0xbeb8_f5c3;
/// FPS/mem 字体解析体 `FUN_6f324ad0(名, 0)`。
pub const FONT_RESOLVE_VA: u32 = 0x6f32_4ad0;

// ─────────────────────────
// 两站（正文概述级——逐句沿留）
// ─────────────────────────

/// FPS 文本站 `FUN_6f3b0bc0`（56 条钉 sha16 `e745577b8e98758e`）。
pub const FPS_STATION_VA: u32 = 0x6f3b_0bc0;
/// mem 文本站 `FUN_6f3b18e0`（78 条钉 sha16 `34064695177e558c`）。
pub const MEM_STATION_VA: u32 = 0x6f3b_18e0;
/// FPS 站首调臂写空串 VA。
pub const EMPTY_STR_VA: u32 = 0x6f95_0d90;
/// FPS 站首调臂记 tick VA。
pub const FPS_TICK_VA: u32 = 0x6fbe_6e4c;
/// FPS 刷新臂格式串 `" FPS: %-4.1f"` VA。
pub const FPS_FMT_VA: u32 = 0x6f99_4008;
/// FPS 刷新臂格式串原文。
pub const FPS_FMT: &str = " FPS: %-4.1f";
/// FPS 计数源 `FUN_6f0e3510(7)`（转无符号）。
pub const FPS_COUNT_VA: u32 = 0x6f0e_3510;
/// FPS 计数源槽号。
pub const FPS_COUNT_ARG: i32 = 7;
/// FPS 计数十元分母 100.0f VA（0x6f9517b8）。
pub const FPS_DIV100_VA: u32 = 0x6f95_17b8;
/// FPS 站节流常数（0x2710／0xfa）。
pub const FPS_THROTTLE: (u32, u32) = (0x2710, 0xfa);

/// 两站接收者落点：`(站, 接收者槽)`（K3 对合——写站 FUN_6f0c1020 接收者）。
pub const STATION_RECEIVERS: [(u32, usize); 2] = [
    (FPS_STATION_VA, FPS_RENDER_OFF),
    (MEM_STATION_VA, MEM_RENDER_OFF),
];

// ─────────────────────────
// 建帧序 op 面（ctor 体序；调用记录承载——不接调用方）
// ─────────────────────────

/// 建帧序 op（[`build_ops`] 产物；序＝ctor/建帧体指令序）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BuildOp {
    /// ctor 清零槽写。
    CtorZeroed {
        /// 槽。
        slot: usize,
    },
    /// 当前广播槽初值 `[bar+0x150]=0xc`。
    CtorSlot {
        /// 槽。
        slot: usize,
        /// 初值。
        value: i32,
    },
    /// 处理器分配＋ctor＋`[bar+0x160]=handler`。
    HandlerInstall {
        /// 分配块。
        alloc: u32,
        /// 断言行。
        line: u32,
        /// 处理器 ctor。
        ctor_va: u32,
        /// 处理器值（显式输入）。
        handler: u32,
        /// 落点槽。
        slot: usize,
    },
    /// 四 String 文本帧按名解析（`FUN_6f0c8ef0(名,0)`）。
    TextFrameResolve {
        /// 序 i。
        i: usize,
        /// 帧名。
        name: &'static str,
        /// 名串 VA。
        name_va: u32,
        /// 落点槽。
        slot: usize,
        /// 帧对象（显式输入）。
        frame: u32,
    },
    /// 盖分配＋ctor＋落点。
    CoverCreate {
        /// 序 i。
        i: usize,
        /// 分配块。
        alloc: u32,
        /// 断言行。
        line: u32,
        /// 盖 ctor。
        ctor_va: u32,
        /// 盖虚表。
        vt: u32,
        /// 落点槽。
        slot: usize,
        /// 盖对象（显式输入）。
        cover: u32,
    },
    /// 盖几何（高/宽/锚——锚 rel=文本帧 i）。
    CoverGeometry {
        /// 序 i。
        i: usize,
        /// 高 setter 值。
        height: f32,
        /// 宽 setter 值。
        width: f32,
        /// 锚槽（slot=2）。
        anchor_slot: usize,
        /// 锚 id。
        anchor_id: usize,
        /// rel＝文本帧 i 对象。
        rel_frame: u32,
    },
    /// 盖绑定 `(5, 6, [bar+0x160])`。
    CoverBind {
        /// 序 i。
        i: usize,
        /// 绑定体。
        bind_va: u32,
        /// 进入码。
        enter: u32,
        /// 离开码。
        leave: u32,
        /// 处理器值。
        handler: u32,
    },
    /// FPS 布防旗清零 `[bar+0x144]=0`。
    FpsMemFlagClear {
        /// 槽。
        slot: usize,
    },
    /// FPS/mem 渲染对象创建（alloc 0xc4B → `FUN_6f0bfb10(bar,2,1)`）。
    FpsMemRender {
        /// false=FPS（`[bar+0x148]`）／true=mem（`[bar+0x14c]`）。
        mem: bool,
        /// 分配块。
        alloc: u32,
        /// 断言行。
        line: u32,
        /// 渲染 ctor（simple_render::CTOR_VA）。
        ctor_va: u32,
        /// 落点槽。
        slot: usize,
        /// 对象（显式输入）。
        render: u32,
    },
    /// FPS/mem 字体＋比例。
    FpsMemFont {
        /// mem 旗。
        mem: bool,
        /// 字体名。
        font: &'static str,
        /// 比例。
        scale: f32,
    },
    /// FPS/mem 帧高。
    FpsMemHeight {
        /// mem 旗。
        mem: bool,
        /// 高。
        height: f32,
    },
    /// FPS/mem 色。
    FpsMemColour {
        /// mem 旗。
        mem: bool,
        /// ARGB。
        colour: u32,
    },
    /// FPS/mem 锚（slot0 rel=bar id2）。
    FpsMemAnchor {
        /// mem 旗。
        mem: bool,
        /// x。
        x: f32,
        /// y。
        y: f32,
    },
}

/// 建帧序（ctor/建帧体指令序）：ctor 前置 → 四盖 i=0..3 → FPS 布防旗清零 →
/// FPS/mem 两渲染（字体/高/色/锚）。对象值＝显式输入（引擎 alloc/按名解析
/// 返回值不建模）。
pub fn build_ops(
    handler: u32,
    frames: &[u32; 4],
    covers: &[u32; 4],
    fps: u32,
    mem: u32,
) -> Vec<BuildOp> {
    let mut ops = Vec::new();
    ops.push(BuildOp::CtorSlot {
        slot: SLOT_OFF,
        value: chain::CTOR_SLOT,
    });
    for &slot in CTOR_ZEROED.iter() {
        ops.push(BuildOp::CtorZeroed { slot });
    }
    ops.push(BuildOp::HandlerInstall {
        alloc: HANDLER_ALLOC,
        line: HANDLER_ALLOC_LINE,
        ctor_va: HANDLER_CTOR_VA,
        handler,
        slot: HANDLER_SLOT_OFF,
    });
    for i in 0..4 {
        ops.push(BuildOp::TextFrameResolve {
            i,
            name: TEXT_FRAME_NAMES[i],
            name_va: TEXT_FRAME_NAME_VA[i],
            slot: TEXT_FRAME_SLOTS[i],
            frame: frames[i],
        });
        ops.push(BuildOp::CoverCreate {
            i,
            alloc: COVER_ALLOC,
            line: COVER_ALLOC_LINES[i],
            ctor_va: COVER_CTOR_VA,
            vt: COVER_VT,
            slot: COVER_SLOTS[i],
            cover: covers[i],
        });
        ops.push(BuildOp::CoverGeometry {
            i,
            height: COVER_HEIGHT,
            width: COVER_WIDTH,
            anchor_slot: COVER_ANCHOR.0,
            anchor_id: COVER_ANCHOR.1,
            rel_frame: frames[i],
        });
        ops.push(BuildOp::CoverBind {
            i,
            bind_va: COVER_BIND_VA,
            enter: COVER_BIND_ARGS.0,
            leave: COVER_BIND_ARGS.1,
            handler,
        });
    }
    ops.push(BuildOp::FpsMemFlagClear {
        slot: chain::FPS_MEM_FLAG_OFF,
    });
    for (mem_flag, render, line) in [
        (false, fps, FPS_MEM_ALLOC_LINES[0]),
        (true, mem, FPS_MEM_ALLOC_LINES[1]),
    ] {
        ops.push(BuildOp::FpsMemRender {
            mem: mem_flag,
            alloc: FPS_MEM_ALLOC,
            line,
            ctor_va: simple_render::CTOR_VA,
            slot: if mem_flag {
                MEM_RENDER_OFF
            } else {
                FPS_RENDER_OFF
            },
            render,
        });
        ops.push(BuildOp::FpsMemFont {
            mem: mem_flag,
            font: TEMPLATE_FONT,
            scale: TEMPLATE_SCALE,
        });
        ops.push(BuildOp::FpsMemHeight {
            mem: mem_flag,
            height: FPS_MEM_HEIGHT,
        });
        ops.push(BuildOp::FpsMemColour {
            mem: mem_flag,
            colour: FPS_MEM_COLOUR,
        });
        ops.push(BuildOp::FpsMemAnchor {
            mem: mem_flag,
            x: if mem_flag { MEM_ANCHOR_X } else { FPS_ANCHOR_X },
            y: FPS_MEM_ANCHOR_Y,
        });
    }
    ops
}
