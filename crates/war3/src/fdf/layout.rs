//! FDF S2 布局求值层（E-0140+E-0143+E-0222）——锚点九宫求值原语、CLayoutFrame
//! 九槽静态契约、六求值器精确引擎与失效环静态语义的纯函数转录。
//!
//! 证据链（docs/evidence/e0140.md、e0143.md、e0222.md；摘要 `evidence/summaries/
//! e0140-layout-bridge.txt`、`e0143-solver-quads.txt`、`e0222-solver-precise.txt`；
//! 目标 Game.dll sha256 `e04d1716…7b09d0c3a`）：
//! - **E-0140 事实①**：CFramePointRelative（vtable `0x6f95d470`，四槽）＝锚点坐标
//!   求值原语。对象 {+0 vtable, +4 相对帧, +8 锚点 id, +0xc offsetX, +0x10
//!   offsetY}（E-0222③：构造寄存器面 ECX=相对帧/EDX=id）；槽1 `FUN_6f0ca6d0`＝
//!   X 求值（**列取 id%3，id 选相对帧矩形分量**——E-0222③ 定谳 to=相对帧九宫位）；
//!   槽2 `FUN_6f0ca7d0`＝Y 求值（行取 id/3）；失败→哨兵 [`SENTINEL`]。
//! - **E-0140 事实②**：CLayoutFrame（vtable `0x6f95cb54`，九槽）＝布局帧契约
//!   （矩形 +0x44..+0x50、有效门 +0x54、尺度 +0x60、位掩码失效分发、槽4 矩形
//!   getter=vt+0x10 目标体、槽8 恒 0 基线门）。
//! - **E-0222 事实②（六求值器族，E-0143「四分量」升格）**：四边求值器
//!   `FUN_6f0bcef0`(c1 左列边/bit0)/`FUN_6f0bdaa0`(c2 首行边/bit1)/
//!   `FUN_6f0bd6d0`(c3 右列边/bit2)/`FUN_6f0bc840`(c0 末行边/bit3) +
//!   **中列求值器 `FUN_6f0bc9c0`(bit4)/中行求值器 `FUN_6f0bca40`(bit5)**。
//!   每体：重入卫兵（this+0x2c 位，置位返哨兵、求值后清位——布局环=重入检测
//!   失败）→ 显式锚查找（[`TEMPLATE_LOOKUP_VAS`]：槽表 **this+8+id×4 按 id 索引
//!   9 槽**，模板 id 序扫描、**哨兵落穿**继续下一 id，非声明序——E-0222①）→
//!   无显式锚走 derive：
//!   * 四边：`bda10(中列/中行值, 对侧边, ±尺寸)`——**cef0 对 d6d0 传 −w、
//!     bc840 对 bdaa0 传 −h（汇编级：`XORPS XMM0,[0x6f95a590]` 符号位掩码取负+
//!     栈传参实证）；对偶侧 +w/+h**（E-0222②组合面定谳）；
//!   * 中列/中行：`bd980(低侧边, 高侧边, +尺寸)`。
//!   合成体精确三支：[`edge_synth`]（bda10：对侧推导 o+s／中值反射 2m−o／
//!   半尺寸 m+s/2）与 [`mid_synth`]（bd980：均值 (a+b)/2／a+s/2／b−s/2）。
//!   瀑布 `FUN_6f0bc910` 只拉四边（c1←cef0、c0←bc840、c3←d6d0、c2←bdaa0）；
//!   中列/中行仅被四边 derive 与自身模板显式锚消费。
//! - **E-0222 事实③（SetPoint 写方全链，E-0140 未决⑤闭合）**：施加方四体
//!   （SetupFrame.cpp [`SETPOINT_APPLIERS`]）遍历 0x1c 节点 {+0 x, +4 y, +8 from,
//!   +0xc to, …名句柄}，名解析 [`NAME_RESOLVER_VA`]（miss→"cannot find frame to
//!   bind point to!"）→ 槽写方 [`SETPOINT_WRITER_VA`] `bd8a0(this, slot=**from**,
//!   relative, id=**to**, x, y, invalidate)`：旧锚注销释放覆写（同 from=后写者
//!   胜）、**偏移原样写入零符号变换**（无全局 y 翻转；唯二符号站点=095300/0946d0
//!   写 RIGHT 槽5 时 X 取负的类 setter 约定）。锚点槽表=**9 槽按 from 索引**
//!   （E-0140 未决⑤槽数勘误：+8..+0x28 含端恰 9）；模板组=own-edge 分组
//!   （c1 查 from∈{0,3,6} 左列……）。装配体 `FUN_6f0bd750` 默认双锚=槽 0/8、
//!   id 0/8、(0,0)、relative=装配传入帧（自指→矩形无效门落空→推导回退）。
//! - **E-0222 事实④（E-0143 未决③闭合）**：槽1（求值编排）5 直调点＝五复合帧
//!   类对槽1 的覆写（this 调整量 0xb4＝CLayoutFrame 次基子对象）：CModelFrame/
//!   CBackdropFrame/CChatEditBar 共用 `FUN_6f0a43c0`、CHighlightFrame
//!   `FUN_6f0a6c70`、CListBox `FUN_6f0adad0`、CChatDisplay `FUN_6f0b4d70`、
//!   CTextArea `FUN_6f0b6050`——拉取式求值由各复合帧类槽1 在自身流程内完成。
//!
//! **规范求解器=[`SlotQuadEval`]**（from 槽表+六求值器精确引擎，E-0222 语义）。
//! [`QuadEval`] 为 E-0222 前近似模型**存留兼容**：其模板匹配键=锚位 to（E-0222
//! 已证匹配键=from 槽），from≠to 的声明在该模型下不与原版语义对齐（E-0216 主菜单
//! 重叠动因即此建模缺位）——render/frameui.rs 在途消费未迁移，迁移归呈现消费窗；
//! 新消费一律走 [`SlotQuadEval`]。
//!
//! **未证不实现**（沿留未决，见 e0222/e0140/e0143 收口注记）：
//! - CFramePointRelative 对 relative==NULL 的行为（bd750 默认锚 relative 非空）；
//! - 名解析四层作用域（[`NAME_RESOLVER_VA`] 内 09ef40/c8fd0/c8ef0/c90b0）；
//! - vt+0x20 非基线实现（哪类帧覆写，E-0140 未决④）：仅转录基线实现；
//! - c0..c3 渲染坐标轴命名（E-0140 未决⑥）：本层按分量号命名；
//! - +0x58/+0x5c 构造初值（尺寸缺省）：构造值 0（`FUN_6f0bc420`，E-0295③）；因子未提供时本层推导路径按不可求值处理——CSpriteFrame 的内容包围盒回退由调用方经 [`factor_or_content`] 顶替（E-0297 事实㉕）。

use crate::fdf::tree::LayoutInputs;

/// 原版 UI 逻辑画布宽（`[0x6f97b49c] = 0.8f`；`CScreenFrame::slot1` `FUN_6f0ca2a0` 恒定
/// 提交 `{0, 0, 0.6, 0.8}`，E-0297 / E-0313）。
pub const UI_SPACE_W: f32 = 0.8;
/// 原版 UI 逻辑画布高（`[0x6f97b498] = 0.6f`；同源）。
pub const UI_SPACE_H: f32 = 0.6;

/// UI 逻辑画布 `[0, 0.8] × [0, 0.6]` → 视口像素 `W × H` 的分轴定标（E-0297 / E-0313 / E-0224）：
/// - `x = W / 0.8`（X 轴与水平边距/宽/九宫横向/文字自适应宽回算）；
/// - `y = H / 0.6`（Y 轴与垂直边距/高/九宫纵向/字号 `FUN_6f17f6e0` 与行高回算）。
///
/// 4:3 下 `x == y`（如 `800×600` 均 `1000.0`），与旧单尺度 `ui_scale` 逐位等价；宽屏或
/// 最大化窗口下 `x != y`，与正交投影 `ortho(0, 0.8, 0, 0.6)` 及鼠标换算 `FUN_6f78a2d0` 精确对齐。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UiScale {
    pub x: f32,
    pub y: f32,
}

impl UiScale {
    /// 各向同性单尺度构造（4:3 基线与既有单 `f32` API 兼容）。
    #[inline]
    pub const fn uniform(scale: f32) -> Self {
        Self { x: scale, y: scale }
    }

    /// 由视口像素 `(width_px, height_px)` 计算分轴定标 `(W/0.8, H/0.6)`。
    #[inline]
    pub fn from_size(width_px: f32, height_px: f32) -> Self {
        Self {
            x: width_px.max(1.0) / UI_SPACE_W,
            y: height_px.max(1.0) / UI_SPACE_H,
        }
    }

    /// 由宿主布局矩形 `host` 计算分轴定标（`host.c = [0, 0, H, W]`）。
    #[inline]
    pub fn from_host(host: &LayoutRect) -> Self {
        Self::from_size(host.c[3] - host.c[1], host.c[2] - host.c[0])
    }

    #[inline]
    pub fn scale_x(self, v_ui: f32) -> f32 {
        v_ui * self.x
    }

    #[inline]
    pub fn scale_y(self, v_ui: f32) -> f32 {
        v_ui * self.y
    }

    #[inline]
    pub fn unscale_x(self, v_px: f32) -> f32 {
        v_px / self.x
    }

    #[inline]
    pub fn unscale_y(self, v_px: f32) -> f32 {
        v_px / self.y
    }
}

// ─────────────────────────
// 活档锚常量（vtable/模板/哨兵/失效环/写方链）
// ─────────────────────────

/// CFramePointRelative vtable VA（RTTI 链定位，E-0140 零桥）。
pub const POINTREL_VTABLE_VA: u32 = 0x6f95_d470;
/// CFramePointRelative 四槽槽值（E-0140 ①：槽0 析构下转 CFramePoint 基、
/// 槽1 X 求值、槽2 Y 求值、槽3 相对帧指针 getter）。
pub const POINTREL_VTABLE: [u32; 4] = [0x6f0c_a580, 0x6f0c_a6d0, 0x6f0c_a7d0, 0x6f0c_a620];

/// CLayoutFrame vtable VA（RTTI 链定位，E-0140 零桥）。
pub const LAYOUTFRAME_VTABLE_VA: u32 = 0x6f95_cb54;
/// CLayoutFrame 九槽槽值（E-0140 ②：槽0 矩形提交+位掩码失效分发、槽1 求值
/// 编排、槽2 析构、槽3 矩形提交 setter、槽4 矩形 getter、槽5 尺度 setter、
/// 槽6/7 宽/高 getter、槽8 Y 基线门基线实现恒 0）。
pub const LAYOUTFRAME_VTABLE: [u32; 9] = [
    0x6f0b_d310,
    0x6f0b_d240,
    0x6f0b_c7a0,
    0x6f0b_d920,
    0x6f0b_ce10,
    0x6f0b_d7e0,
    0x6f0b_ce40,
    0x6f0b_cdf0,
    0x6f0b_9740,
];

/// 四边 own-edge 锚点模板 VA（E-0143 ①模板实参 + E-0222② own-edge 分组定谳；
/// 序=[C1,C2,C3,C0]）。c1 查 from∈{0,3,6}（own 左列）、c2 查 from∈{0,1,2}
/// （own 首行）、c3 查 from∈{2,5,8}（own 右列）、c0 查 from∈{6,7,8}（own 末行）。
pub const EDGE_TEMPLATE_VAS: [u32; 4] = [0x6f95_cb90, 0x6f95_cb9c, 0x6f95_cba8, 0x6f95_cbb4];
/// 四边 own-edge 模板内容物（0xc 间隔 3×dword 锚 id 组；序=[C1,C2,C3,C0]）。
pub const EDGE_TEMPLATE_IDS: [[u32; 3]; 4] = [[0, 3, 6], [0, 1, 2], [2, 5, 8], [6, 7, 8]];
/// 中列/中行模板 VA（E-0222②：消费方=FUN_6f0bc9c0/FUN_6f0bca40 本体，
/// xrefs 0x6f0bc9de/0x6f0bca5e∈体内定谳）。序=[MidX, MidY]。
pub const MID_TEMPLATE_VAS: [u32; 2] = [0x6f95_cb78, 0x6f95_cb84];
/// 中列/中行模板内容物（MidX={1,4,7} own 中列、MidY={3,4,5} own 中行）。
pub const MID_TEMPLATE_IDS: [[u32; 3]; 2] = [[1, 4, 7], [3, 4, 5]];

/// 四边求值器 VA（序=[cef0→c1, bc840→c0, d6d0→c3, bdaa0→c2]＝瀑布序，E-0140④）。
pub const QUAD_EVALUATOR_VAS: [u32; 4] = [0x6f0b_cef0, 0x6f0b_c840, 0x6f0b_d6d0, 0x6f0b_daa0];
/// 中列/中行求值器 VA（E-0222②新锚；序=[MidX, MidY]）。
pub const MID_EVALUATOR_VAS: [u32; 2] = [0x6f0b_c9c0, 0x6f0b_ca40];

/// 边合成体 VA（`FUN_6f0bda10`，四边 derive 共用三支合成，E-0222②）。
pub const EDGE_SYNTH_VA: u32 = 0x6f0b_da10;
/// 中值合成体 VA（`FUN_6f0bd980`，callers 恰=[bc9c0, bca40]，E-0222②）。
pub const MID_SYNTH_VA: u32 = 0x6f0b_d980;
/// 锚点模板查找体 VA（序=[X=bcd10, Y=bcd80]；槽表 this+8+id×4 扫描，E-0222①）。
pub const TEMPLATE_LOOKUP_VAS: [u32; 2] = [0x6f0b_cd10, 0x6f0b_cd80];
/// 浮点符号位掩码常量 VA（cef0/bc840 取负 = `XORPS XMM0,[本址]`，E-0222②汇编）。
pub const SIGN_MASK_VA: u32 = 0x6f95_a590;
/// 符号位掩码 16 字节（00000080 ×4，read_bytes 实证）。
pub const SIGN_MASK_BYTES: [u8; 16] = [
    0x00, 0x00, 0x00, 0x80, 0x00, 0x00, 0x00, 0x80, 0x00, 0x00, 0x00, 0x80, 0x00, 0x00, 0x00, 0x80,
];

/// SetPoint 槽写方 VA（`FUN_6f0bd8a0`＝bd8a0(this, slot=from, relative, id=to,
/// x, y, invalidate)，偏移原样写入，E-0222③）。
pub const SETPOINT_WRITER_VA: u32 = 0x6f0b_d8a0;
/// 槽写方尾 6 字节（`pop edi/esi/ebx; pop ebp; ret 0x18`＝6 栈参调用约定）。
pub const SETPOINT_WRITER_TAIL: [u8; 6] = [0x5f, 0x5e, 0x5b, 0x5d, 0xc2, 0x18];
/// CFramePointRelative 分配器 VA（构造：+4 relative←ECX/+8 id←EDX/
/// +0xc/+0x10 偏移←栈参，E-0222③）。
pub const ANCHOR_ALLOCATOR_VA: u32 = 0x6f0c_a670;
/// SetPoint 帧名解析体 VA（四层作用域链未证=E-0222 未决②）。
pub const NAME_RESOLVER_VA: u32 = 0x6f09_4fb0;
/// SetupFrame.cpp 施加方四体（节点 0x1c 步进遍历+bd8a0 施加；序=体地址升序）。
pub const SETPOINT_APPLIERS: [u32; 4] = [0x6f09_5b20, 0x6f09_5df0, 0x6f09_64a0, 0x6f09_6610];
/// 装配体 VA（`FUN_6f0bd750`：默认双锚=槽 0/8、id 0/8、(0,0)、relative=装配实参）。
pub const ASSEMBLER_VA: u32 = 0x6f0b_d750;
/// 默认锚槽位（装配体 bd750 直写 +8/+0x28；id 同槽位）。
pub const DEFAULT_ANCHOR_SLOTS: [u32; 2] = [0, 8];

/// 求值失败哨兵 VA（`DAT_6fbba120`，E-0140 四处一致）。**活档复核（E-0143 刀）**：
/// 该 VA 落 .data 虚拟尾（RVA 0xbba120 超出 .data raw 区 0x5f000）＝运行时
/// 初始化槽，冻结像内无文件字节，证据库亦无值记录——**原哨兵数值未证**
/// （沿留未决，见 e0140 收口注记）。
pub const SENTINEL_VA: u32 = 0x6fbba120;
/// 求值失败哨兵的**移植取值**（自选可区别失败值 −∞，不冒充原版数值——
/// 原值为运行时初始化的 float，见 [`SENTINEL_VA`]）。语义面同构：求值
/// 失败/重入环/瀑布任一分量命中 → 失败标记，float 等值比较消费，哨兵值
/// 本身不参与算术。
pub const SENTINEL: f32 = f32::NEG_INFINITY;

/// 矩形提交 ε 比较阈（`FUN_6f0bd310`/`FUN_6f0bd7e0` 常数 2.3841858e-07＝2^-22；
/// E-0140 记「FLT_EPSILON」系原档措辞）。
pub const RECT_EPS: f32 = 2.384_185_8e-7;

// 对象字段偏移（E-0140 ①②③槽体反推布局 + E-0222①③ 槽表/写方实证）。
/// 锚点计数（装配体清锚点遍历 `this+4`，E-0140 ③）。
pub const OFF_ANCHOR_COUNT: u32 = 0x4;
/// 锚点槽表首（**9 槽按锚位 id 索引**：槽 i @ this+8+i×4，+8..+0x28 含端——
/// E-0222① 定谳，勘 E-0140 未决⑤「0x20/4=8 槽跨度推断」）。
pub const OFF_ANCHOR_ARRAY: u32 = 0x8;
/// 锚点槽表槽数（id 0..8；E-0222①）。
pub const ANCHOR_SLOT_COUNT: usize = 9;
/// 四分量+中列/中行重入卫兵位标志（E-0143 ① + E-0222②：bit0=cef0/bit1=bdaa0/
/// bit2=d6d0/bit3=bc840/bit4=bc9c0/bit5=bca40）。
pub const OFF_GUARD_BITS: u32 = 0x2c;
/// FRAMENODE 链对（+0x3c/+0x40；失效分发遍历头在 +0x40，E-0140 ②③）。
pub const OFF_FRAMENODE_HEAD: u32 = 0x40;
/// 当前矩形四分量首（c0/c1/c2/c3 → +0x44/+0x48/+0x4c/+0x50，E-0140 ②）。
pub const OFF_RECT: u32 = 0x44;
/// 布局有效标志（0=待重算；槽4 无效不上报、槽3 置 1，E-0140 ②）。
pub const OFF_VALID: u32 = 0x54;
/// 宽因子（槽6 `FUN_6f0bce40`＝scale×+0x58；构造值 0＝`FUN_6f0bc420`，E-0295③）。
pub const OFF_WIDTH_FACTOR: u32 = 0x58;
/// 高因子（槽7 `FUN_6f0bcdf0`＝scale×+0x5c；构造值 0＝`FUN_6f0bc420`，E-0295③）。
pub const OFF_HEIGHT_FACTOR: u32 = 0x5c;
/// 尺度（槽5 setter ε 内变化才失效+插环，E-0140 ②）。
pub const OFF_SCALE: u32 = 0x60;
/// 额外通知门（槽3 提交后 ≠0 时 `FUN_6f0bc8d0(1)`，体未证=E-0140 未决③）。
pub const OFF_NOTIFY_GATE: u32 = 0x64;

/// 槽0 失效分发：分量变位掩码（序=[c0,c1,c2,c3]；E-0140 ②「{0x3 变/0x5/0xa/0xc}」
/// 按 `FUN_6f0bd310` 逐分量对齐：param[0]→0xc、param[1]→0x5、param[2]→0x3、
/// param[3]→0xa）。
pub const MASK_COMPONENT_CHANGE: [u32; 4] = [0xc, 0x5, 0x3, 0xa];
/// 槽0 失效分发：X 跨度（c3−c1）变位（原档标签「0x10 高变」——跨度↔宽高
/// 命名待渲染轴核对，E-0140 未决⑥）。
pub const MASK_SPAN_CHANGE_X: u32 = 0x10;
/// 槽0 失效分发：Y 跨度（c2−c0）变位（原档标签「0x20 宽变」）。
pub const MASK_SPAN_CHANGE_Y: u32 = 0x20;
/// 槽0 失效分发：宽或高（跨度）为 0 时的全分量失效位（|=0xf）。
pub const MASK_ZERO_SPAN: u32 = 0xf;
/// FRAMENODE 节点关心位字段偏移（`FUN_6f0bd310` 遍历 node+0x10 & 掩码）。
pub const FRAMENODE_FLAGS_OFF: u32 = 0x10;
/// FRAMENODE 链后继字段偏移（`FUN_6f0bd310` 遍历 node+8；头=帧 +0x40）。
pub const FRAMENODE_NEXT_OFF: u32 = 0x8;
/// 装配/槽写方 FRAMENODE 注册初始关心位（bd750/bd8a0 均 `FUN_6f0bd520(…,0xf)`，
/// E-0140 ③ + E-0222③）。
pub const FRAMENODE_INITIAL_CARE: u32 = 0xf;

/// 失效环头 VA（`PTR_LOOP_6fb6641c`；插环体 `FUN_6f0bd630` 头插，E-0140 ③）。
pub const LOOP_HEAD_VA: u32 = 0x6fb6_641c;
/// 失效环尾指针槽 VA（初始化桩写入 ~环头 哨兵，E-0143 ②）。
pub const LOOP_TAIL_VA: u32 = 0x6fb6_6420;
/// 插环体变基（`DAT_6fb66418 + ecx`，E-0140 ③）。
pub const LOOP_BASE_DAT_VA: u32 = 0x6fb6_6418;
/// 失效环静态初始化桩 VA（E-0143 ②勘误：**非遍历方**；环头尾互反哨兵 + CRT
/// atexit 注册；桩体 24 字节＝`mov eax,0x6fb6641c; not eax; push 0x6f943e70;
/// mov [0x6fb66420],eax; call <atexit>; pop ecx; ret`）。
pub const LOOP_INIT_STUB_VA: u32 = 0x6f00_2e00;
/// 初始化桩字节长。
pub const LOOP_INIT_STUB_LEN: usize = 24;
/// 桩内 atexit 族调用目标（`call rel32` 解码＝`0x6f77121f`）。
pub const LOOP_INIT_ATEXIT_VA: u32 = 0x6f77_121f;
/// 桩内 atexit 注册实参（指向 CRT 退出清理体 `0x6f943e70`）。
pub const LOOP_INIT_ATEXIT_ARG_VA: u32 = 0x6f94_3e70;

/// 拉取式求值触发面：槽1（`FUN_6f0bd240` 求值编排）5 个直接调用点
/// （E-0143 ③；E-0222④ 归属＝五复合帧类槽1 覆写体，见 [`EVAL_TRIGGER_VTABLES`]）。
pub const EVAL_TRIGGERS: [u32; 5] = [
    0x6f0a_43c0,
    0x6f0a_6c70,
    0x6f0a_dad0,
    0x6f0b_4d70,
    0x6f0b_6050,
];
/// 直调点槽1 覆写的 vtable 归属（E-0222④ RTTI 定谳：(类名, vtable 基址,
/// 覆写体 VA)）。CModelFrame/CBackdropFrame/CChatEditBar 三类共用
/// `FUN_6f0a43c0`；vtable−4=RTTI COL、COL+4=**this 调整量 0xb4**＝CLayoutFrame
/// 次基子对象（[`TRIGGER_VTABLE_ADJUSTOR`]）、COL+0xC=TD 绝对 VA、TD+0x8=
/// ".?AV<类名>@@"。
pub const EVAL_TRIGGER_VTABLES: [(&'static str, u32, u32); 7] = [
    ("CModelFrame", 0x6f95_abe0, 0x6f0a_43c0),
    ("CBackdropFrame", 0x6f95_ad38, 0x6f0a_43c0),
    ("CChatEditBar", 0x6f98_fdb8, 0x6f0a_43c0),
    ("CHighlightFrame", 0x6f95_aebc, 0x6f0a_6c70),
    ("CListBox", 0x6f95_bc54, 0x6f0a_dad0),
    ("CChatDisplay", 0x6f95_c5c0, 0x6f0b_4d70),
    ("CTextArea", 0x6f95_c724, 0x6f0b_6050),
];
/// 槽1 覆写 vtable 的 RTTI this 调整量（七 vtable 一致=0xb4，E-0222④）。
pub const TRIGGER_VTABLE_ADJUSTOR: u32 = 0xb4;

// ─────────────────────────
// 锚点九宫求值原语（E-0140 ①，CFramePointRelative 槽1/槽2）
// ─────────────────────────

/// 布局矩形四分量（存储序 [c0,c1,c2,c3]＝帧 +0x44/+0x48/+0x4c/+0x50；求解瀑布
/// param 下标同序）。分量↔边绑定（E-0222② own-edge 模板分组+E-0140① 九宫矩阵
/// 对合）：X 对 {c1,c3}（c1=own 左列锚定边、c3=own 右列锚定边）、Y 对 {c0,c2}
/// （c0=own 末行锚定边、c2=own 首行锚定边）；渲染坐标轴命名未证（E-0140 未决⑥）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayoutRect {
    pub c: [f32; 4],
}

/// 锚点坐标求值（X，槽1 `FUN_6f0ca6d0`）。`id`=锚对象 +8 位＝**SetPoint to**
/// （相对帧九宫位，E-0222③ 定谳）。
///
/// - `relative=None`：相对帧 vt+0x10 矩形 getter 失败（含槽4 有效门 0）→ 哨兵；
/// - `gate=None`：vt+0x20 门虚调失败 → 哨兵；`Some(false)`＝基线实现（恒 0，
///   不变换）；`Some(true)`＝非 0 门（按体反编译：X 对 {c1,c3} 做 −c1 平移；
///   非基线实现归属未证=E-0140 未决④）；
/// - 九宫：列取 `id%3`（0/3/6 左列→offsetX×scale+c1；1/4/7 中列→
///   (c3+c1)×0.5+offsetX×scale；2/5/8 右列→offsetX×scale+c3）；id 出 0..8
///   （switch 落穿）→ 哨兵。
pub fn anchor_x(
    id: u32,
    offset_x: f32,
    scale: f32,
    relative: Option<LayoutRect>,
    gate: Option<bool>,
) -> f32 {
    let Some(r) = relative else { return SENTINEL };
    let Some(shift) = gate else { return SENTINEL };
    let (lo, hi) = if shift {
        (0.0, r.c[3] - r.c[1])
    } else {
        (r.c[1], r.c[3])
    };
    if id > 8 {
        return SENTINEL;
    }
    match id % 3 {
        0 => offset_x * scale + lo,
        1 => (hi + lo) * 0.5 + offset_x * scale,
        _ => offset_x * scale + hi,
    }
}

/// 锚点坐标求值（Y，槽2 `FUN_6f0ca7d0`）。行取 `id/3`：0/1/2 首行→
/// offsetY×scale+c2；3/4/5 中行→(c2+c0)×0.5+offsetY×scale；6/7/8 末行→
/// offsetY×scale+c0。非 0 门对 Y 对 {c0,c2} 做 −c0 平移；其余哨兵条件同
/// [`anchor_x`]。
pub fn anchor_y(
    id: u32,
    offset_y: f32,
    scale: f32,
    relative: Option<LayoutRect>,
    gate: Option<bool>,
) -> f32 {
    let Some(r) = relative else { return SENTINEL };
    let Some(shift) = gate else { return SENTINEL };
    let (lo, hi) = if shift {
        (0.0, r.c[2] - r.c[0])
    } else {
        (r.c[0], r.c[2])
    };
    if id > 8 {
        return SENTINEL;
    }
    match id / 3 {
        0 => offset_y * scale + hi,
        1 => (hi + lo) * 0.5 + offset_y * scale,
        _ => offset_y * scale + lo,
    }
}

// ─────────────────────────
// CLayoutFrame 九槽契约的纯函数面（E-0140 ②）
// ─────────────────────────

/// 槽4 矩形 getter（`FUN_6f0bce10`）：+0x54==0（无效）→ `None`（原体返 0
/// 不上报）；有效 → 拷出四分量（原体返 1）。
pub fn rect_report(valid: bool, rect: &LayoutRect) -> Option<LayoutRect> {
    valid.then_some(*rect)
}

/// 槽6/7 宽/高 getter（`FUN_6f0bce40`/`FUN_6f0bcdf0`）：scale(+0x60)×因子
/// （+0x58/+0x5c）。
pub fn extent(scale: f32, factor: f32) -> f32 {
    scale * factor
}

/// CSpriteFrame 槽6/7 覆写（`FUN_6f0a3320`／`FUN_6f0a3260`，E-0297 事实㉕）：
/// 基类结果（scale×因子）为 0／NaN——因子未声明＝构造值 0（`FUN_6f0bc420`）
/// ——时回退内容包围盒（CModelData +8/+0x14＝文件 MODL 界 ×内容 scale〔精灵
/// +0xe8〕，UI 域单位）；无内容仍不可求值（`None`＝零尺寸于锚点、`+0x108`=0）。
/// `declared`＝FDF Width/Height 声明值。
pub fn factor_or_content(scale: f32, declared: Option<f32>, content: Option<f32>) -> Option<f32> {
    match declared {
        Some(f) => {
            let base = extent(scale, f);
            if base != 0.0 && !base.is_nan() {
                Some(f)
            } else {
                content
            }
        }
        None => content,
    }
}

/// `CTextFrame` 槽6/7 零尺寸判别 ε（`[0x6f95a884] = 0x34800000 = 2.3841858e-7f`，E-0315 事实①）。
pub const TEXT_ZERO_EPS: f32 = f32::from_bits(0x3480_0000);

/// `CTextFrame` 槽6/7 空串／零测兜底最小跨度（`[0x6f95b198] = 0x33d6bf95 = 1e-7f`，E-0315 事实①）。
pub const TEXT_MIN_EXTENT: f32 = f32::from_bits(0x33d6_bf95);

/// `CTextFrame` 槽6/7 覆写（`0x6f0a9b80` GetWidth / `0x6f0a9770` GetHeight，E-0315 事实①）：
/// 先取基类 `scale * declared`；若绝对值 `< TEXT_ZERO_EPS`（含未声明构造值 0），
/// 则采用自适应文本测量值 `measured`（UI 域单位）；若无文本或结果为精确 `0.0`，
/// 一律兜底返回 [`TEXT_MIN_EXTENT`]（`1e-7f`），防止 `edge_synth` 因 `s == 0` 推导失败。
pub fn text_extent_e0315(scale: f32, declared: Option<f32>, measured: Option<f32>) -> f32 {
    if let Some(f) = declared {
        let base = extent(scale, f);
        if !base.is_nan() && base.abs() >= TEXT_ZERO_EPS {
            return base;
        }
    }
    match measured {
        Some(m) if m != 0.0 && !m.is_nan() => m,
        _ => TEXT_MIN_EXTENT,
    }
}

/// [`text_extent_e0315`] 的因子形态（供 [`SlotQuadEval`] 经 `scale * factor` 消费；
/// `measured_factor` 与 `declared` 同为 FDF UI 域单位）。
pub fn text_factor_or_measured(
    scale: f32,
    declared: Option<f32>,
    measured_factor: Option<f32>,
) -> f32 {
    if let Some(f) = declared {
        let base = extent(scale, f);
        if !base.is_nan() && base.abs() >= TEXT_ZERO_EPS {
            return f;
        }
    }
    match measured_factor {
        Some(m) if m != 0.0 && !m.is_nan() => m,
        _ => TEXT_MIN_EXTENT,
    }
}

/// 槽5 尺度 setter（`FUN_6f0bd7e0`）的 ε 变化门：ε ≤ |new−old| 才失效+插环。
pub fn scale_changed(old: f32, new: f32) -> bool {
    RECT_EPS <= (new - old).abs()
}

/// 槽0 矩形提交的位掩码失效分发（`FUN_6f0bd310` 逐分量 ε 比较）。
///
/// 掩码位（与 [`MASK_COMPONENT_CHANGE`]/[`MASK_SPAN_CHANGE_X`]/
/// [`MASK_SPAN_CHANGE_Y`]/[`MASK_ZERO_SPAN`] 对应）：分量 c2/c1/c3/c0 变 →
/// 0x3/0x5/0xa/0xc；X 跨度（c3−c1）变 → 0x10；Y 跨度（c2−c0）变 → 0x20；
/// 旧跨度任一为 0 → |=0xf。
pub fn invalidation_mask(old: &LayoutRect, new: &LayoutRect) -> u32 {
    let old_span_y = old.c[2] - old.c[0];
    let old_span_x = old.c[3] - old.c[1];
    let mut mask = 0u32;
    if RECT_EPS <= (new.c[2] - old.c[2]).abs() {
        mask |= MASK_COMPONENT_CHANGE[2];
    }
    if RECT_EPS <= (new.c[1] - old.c[1]).abs() {
        mask |= MASK_COMPONENT_CHANGE[1];
    }
    if RECT_EPS <= (new.c[3] - old.c[3]).abs() {
        mask |= MASK_COMPONENT_CHANGE[3];
    }
    if RECT_EPS <= (new.c[0] - old.c[0]).abs() {
        mask |= MASK_COMPONENT_CHANGE[0];
    }
    if RECT_EPS <= ((new.c[2] - new.c[0]) - old_span_y).abs() {
        mask |= MASK_SPAN_CHANGE_Y;
    }
    if RECT_EPS <= ((new.c[3] - new.c[1]) - old_span_x).abs() {
        mask |= MASK_SPAN_CHANGE_X;
    }
    if old_span_x == 0.0 || old_span_y == 0.0 {
        mask |= MASK_ZERO_SPAN;
    }
    mask
}

/// 槽0 尾部 FRAMENODE 位掩码失效分发遍历（`for n=+0x40; n>0; n=*(n+8)`，
/// `node+0x10 关心位 & 掩码` 命中 → 对该子帧插失效环）：返回命中子帧下标
/// （链序）。侵入式链形状见 [`FRAMENODE_NEXT_OFF`]/[`FRAMENODE_FLAGS_OFF`]，
/// 此处以关心位序列承载链内容。
pub fn framende_hits(child_care_flags: &[u32], mask: u32) -> impl Iterator<Item = usize> + '_ {
    child_care_flags
        .iter()
        .enumerate()
        .filter(move |&(_, &care)| (care & mask) != 0)
        .map(|(i, _)| i)
}

// ─────────────────────────
// 求值器族（E-0222 ②）：边合成/中值合成精确三支 + 六分量边
// ─────────────────────────

/// 边合成体（`FUN_6f0bda10` 逐支转录，E-0222②；m=中列/中行值、o=对侧边、
/// s=带号尺寸）：
/// ① m=哨兵 ∧ o 有效 ∧ s≠0 → `o+s`（对侧推导；±尺寸最小闭合式在此支成立）；
/// ② m、o 均有效 → `2m−o`（对侧边对中值反射）；
/// ③ m 有效 ∧ o=哨兵 ∧ s≠0 → `m+s/2`（半尺寸）；
/// 其余（含 s==0 且命中①③条件失败面）→ 哨兵。
pub fn edge_synth(mid: f32, opposite: f32, signed_size: f32) -> f32 {
    if mid == SENTINEL {
        if opposite != SENTINEL && signed_size != 0.0 {
            return opposite + signed_size;
        }
    } else if opposite != SENTINEL {
        return (mid - opposite) + mid;
    }
    if mid != SENTINEL && signed_size != 0.0 {
        return signed_size * 0.5 + mid;
    }
    SENTINEL
}

/// 中值合成体（`FUN_6f0bd980` 逐支转录，E-0222②；a=低侧边、b=高侧边、
/// s=尺寸）：双侧有效 → `(a+b)/2`；仅 a ∧ s≠0 → `a+s/2`；仅 b ∧ s≠0 →
/// `b−s/2`；其余 → 哨兵。
pub fn mid_synth(a: f32, b: f32, size: f32) -> f32 {
    if a != SENTINEL {
        if b != SENTINEL {
            return (a + b) * 0.5;
        }
        if size != 0.0 {
            return size * 0.5 + a;
        }
    }
    if b != SENTINEL && size != 0.0 {
        return b - size * 0.5;
    }
    SENTINEL
}

/// 六分量求值边（E-0222②六求值器族；四边=瀑布分量，中列/中行=四边 derive
/// 与自身模板显式锚消费面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuadEdge {
    /// c1（rect[1]）：own 左列边。模板 `0x6f95cb90`={0,3,6}；卫兵 bit0；
    /// `FUN_6f0bcef0`；derive= [`edge_synth`]([`QuadEdge::MidX`], C3, **−w**)。
    C1,
    /// c2（rect[2]）：own 首行边。模板 `0x6f95cb9c`={0,1,2}；卫兵 bit1；
    /// `FUN_6f0bdaa0`；derive= [`edge_synth`]([`QuadEdge::MidY`], C0, **+h**)。
    C2,
    /// c3（rect[3]）：own 右列边。模板 `0x6f95cba8`={2,5,8}；卫兵 bit2；
    /// `FUN_6f0bd6d0`；derive= [`edge_synth`]([`QuadEdge::MidX`], C1, **+w**)。
    C3,
    /// c0（rect[0]）：own 末行边。模板 `0x6f95cbb4`={6,7,8}；卫兵 bit3；
    /// `FUN_6f0bc840`；derive= [`edge_synth`]([`QuadEdge::MidY`], C2, **−h**)。
    C0,
    /// 中列值（非瀑布分量）。模板 `0x6f95cb78`={1,4,7}；卫兵 bit4；
    /// `FUN_6f0bc9c0`；derive= [`mid_synth`](C1, C3, +w)。
    MidX,
    /// 中行值（非瀑布分量）。模板 `0x6f95cb84`={3,4,5}；卫兵 bit5；
    /// `FUN_6f0bca40`；derive= [`mid_synth`](C0, C2, +h)。
    MidY,
}

impl QuadEdge {
    /// own-edge 显式锚查找模板（锚 id 三元组；四边见 [`EDGE_TEMPLATE_IDS`]、
    /// 中列/中行见 [`MID_TEMPLATE_IDS`]）。
    pub fn template(self) -> [u32; 3] {
        match self {
            QuadEdge::C1 => EDGE_TEMPLATE_IDS[0],
            QuadEdge::C2 => EDGE_TEMPLATE_IDS[1],
            QuadEdge::C3 => EDGE_TEMPLATE_IDS[2],
            QuadEdge::C0 => EDGE_TEMPLATE_IDS[3],
            QuadEdge::MidX => MID_TEMPLATE_IDS[0],
            QuadEdge::MidY => MID_TEMPLATE_IDS[1],
        }
    }

    /// 模板 VA（四边见 [`EDGE_TEMPLATE_VAS`]、中列/中行见 [`MID_TEMPLATE_VAS`]）。
    pub fn template_va(self) -> u32 {
        match self {
            QuadEdge::C1 => EDGE_TEMPLATE_VAS[0],
            QuadEdge::C2 => EDGE_TEMPLATE_VAS[1],
            QuadEdge::C3 => EDGE_TEMPLATE_VAS[2],
            QuadEdge::C0 => EDGE_TEMPLATE_VAS[3],
            QuadEdge::MidX => MID_TEMPLATE_VAS[0],
            QuadEdge::MidY => MID_TEMPLATE_VAS[1],
        }
    }

    /// 求值器体 VA（[`QUAD_EVALUATOR_VAS`]/[`MID_EVALUATOR_VAS`]）。
    pub fn evaluator_va(self) -> u32 {
        match self {
            QuadEdge::C1 => QUAD_EVALUATOR_VAS[0],
            QuadEdge::C0 => QUAD_EVALUATOR_VAS[1],
            QuadEdge::C3 => QUAD_EVALUATOR_VAS[2],
            QuadEdge::C2 => QUAD_EVALUATOR_VAS[3],
            QuadEdge::MidX => MID_EVALUATOR_VAS[0],
            QuadEdge::MidY => MID_EVALUATOR_VAS[1],
        }
    }

    /// 重入卫兵位（this+0x2c；bit0..bit3=四边、bit4/5=中列/中行，E-0143①+
    /// E-0222②）。
    pub fn guard_bit(self) -> u32 {
        match self {
            QuadEdge::C1 => 1 << 0,
            QuadEdge::C2 => 1 << 1,
            QuadEdge::C3 => 1 << 2,
            QuadEdge::C0 => 1 << 3,
            QuadEdge::MidX => 1 << 4,
            QuadEdge::MidY => 1 << 5,
        }
    }

    /// 轴：true=X（宽 getter/模板列族）、false=Y（高 getter/模板行族）。
    pub fn is_x(self) -> bool {
        matches!(self, QuadEdge::C1 | QuadEdge::C3 | QuadEdge::MidX)
    }

    /// 对侧边分量（X 对 {C1,C3}、Y 对 {C0,C2}；Mid→自身，不参与 derive 对偶）。
    pub fn opposite(self) -> QuadEdge {
        match self {
            QuadEdge::C1 => QuadEdge::C3,
            QuadEdge::C2 => QuadEdge::C0,
            QuadEdge::C3 => QuadEdge::C1,
            QuadEdge::C0 => QuadEdge::C2,
            QuadEdge::MidX => QuadEdge::MidX,
            QuadEdge::MidY => QuadEdge::MidY,
        }
    }

    /// 本边的 derive 路径中值边（四边→中列/中行；Mid→自身）。
    pub fn mid(self) -> QuadEdge {
        match self {
            QuadEdge::C1 | QuadEdge::C3 => QuadEdge::MidX,
            QuadEdge::C0 | QuadEdge::C2 => QuadEdge::MidY,
            QuadEdge::MidX | QuadEdge::MidY => self,
        }
    }

    /// 本边 derive 路径的对偶边（MidX 低侧=C1 高侧=C3；MidY 低侧=C0 高侧=C2；
    /// 四边=opposite）。
    pub fn derive_pair(self) -> (QuadEdge, QuadEdge) {
        match self {
            QuadEdge::MidX => (QuadEdge::C1, QuadEdge::C3),
            QuadEdge::MidY => (QuadEdge::C0, QuadEdge::C2),
            other => (other.opposite(), other),
        }
    }

    /// 无显式锚时本边的带号尺寸（求值器实参形状：cef0=−w、d6d0=+w、
    /// bdaa0=+h、bc840=−h；E-0222②汇编级定谳，符号位掩码取负+栈传参）。
    pub fn derive_sign(self) -> f32 {
        match self {
            QuadEdge::C1 | QuadEdge::C0 => -1.0,
            QuadEdge::C3 | QuadEdge::C2 => 1.0,
            QuadEdge::MidX | QuadEdge::MidY => 1.0,
        }
    }
}

/// 显式锚点（CFramePointRelative 转录模型：{+4 相对帧矩形, +8 锚位 id, +0xc/
/// +0x10 偏移}）。`anchor`＝**SetPoint to**（相对帧九宫位，E-0222③ 定谳）；
/// `relative`＝相对帧槽4 矩形 getter 结果（`None`=无效/失败→该锚求值=哨兵，
/// 模板扫描落穿继续）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnchorBinding {
    pub anchor: u32,
    pub offset: [f32; 2],
    pub relative: Option<LayoutRect>,
}

/// 规范六求值器引擎输入（E-0222 语义）：**槽表 [Option; 9] 按锚位 id 索引**
/// （槽 i = SetPoint `from` 写入位，bd8a0 `this+8+slot×4` 转录）+ 宽高因子
/// （+0x58/+0x5c，构造值 0 故未声明记 `None`）+ 尺度（+0x60）。
#[derive(Debug, Clone, PartialEq)]
pub struct SlotQuadEval {
    pub slots: [Option<AnchorBinding>; ANCHOR_SLOT_COUNT],
    pub width_factor: Option<f32>,
    pub height_factor: Option<f32>,
    pub scale: f32,
}

impl SlotQuadEval {
    /// 从 E-0116 定义树布局输入构造：SetPoint 序列按 **from 槽写入**（同 from
    /// 后写者胜＝bd8a0 旧锚注销释放覆写语义，E-0222③）；`anchor` 取 anchor_to、
    /// 偏移取 x/y（f64→f32，原对象 +0xc/+0x10 float，**y 原样写入零变换**）；
    /// 名字由 `resolve` 解析为相对帧矩形（原版施加方名解析=
    /// [`NAME_RESOLVER_VA`]，四层作用域未证=E-0222 未决②，此处调用方闭包）。
    /// `from ≥ 9` 的声明在解析层不可达（锚名表 0..9），越界按丢弃登记。
    /// `set_all_points` 旗标不在此层消费：声明→四角锚的施加侧写方未证
    /// （E-0140 未决⑤沿留——bd8a0/施加方四体均未见 SetAllPoints 处理），求值
    /// 侧四角全查中语义由槽表自身表达（from 0/2/6/8 恰入四边模板组）。
    pub fn from_layout_inputs(
        inputs: &LayoutInputs,
        scale: f32,
        resolve: impl Fn(&str) -> Option<LayoutRect>,
    ) -> Self {
        let mut slots = [const { None }; ANCHOR_SLOT_COUNT];
        for p in &inputs.points {
            let slot = p.anchor_from;
            if slot < ANCHOR_SLOT_COUNT {
                slots[slot] = Some(AnchorBinding {
                    anchor: p.anchor_to as u32,
                    offset: [p.x as f32, p.y as f32],
                    relative: resolve(&p.name),
                });
            }
        }
        Self {
            slots,
            width_factor: inputs.width.map(|v| v as f32),
            height_factor: inputs.height.map(|v| v as f32),
            scale,
        }
    }

    /// 求解瀑布（`FUN_6f0bc910`）：c1←cef0、c0←bc840、c3←d6d0、c2←bdaa0
    /// （调用序照录；卫兵逐体清位＝跨调用共享等价）；任一分量＝哨兵 → `None`
    /// （整体 0，保持无效待重算）。
    pub fn solve(&self) -> Option<LayoutRect> {
        self.solve_xy(self.scale, self.scale)
    }

    /// 分轴定标求解瀑布（`scale_x = W/0.8`、`scale_y = H/0.6`；E-0297 / E-0313）：
    /// X 轴（`C1/C3/MidX`）用 `scale_x`，Y 轴（`C0/C2/MidY`）用 `scale_y`；两轴互不串扰，
    /// `scale_x == scale_y == self.scale` 时与 [`Self::solve`] 逐位等价。
    pub fn solve_xy(&self, scale_x: f32, scale_y: f32) -> Option<LayoutRect> {
        let mut guard = 0u32;
        let c1 = self.eval_xy(&mut guard, QuadEdge::C1, scale_x, scale_y);
        if c1 == SENTINEL {
            return None;
        }
        let c0 = self.eval_xy(&mut guard, QuadEdge::C0, scale_x, scale_y);
        if c0 == SENTINEL {
            return None;
        }
        let c3 = self.eval_xy(&mut guard, QuadEdge::C3, scale_x, scale_y);
        if c3 == SENTINEL {
            return None;
        }
        let c2 = self.eval_xy(&mut guard, QuadEdge::C2, scale_x, scale_y);
        if c2 == SENTINEL {
            return None;
        }
        Some(LayoutRect {
            c: [c0, c1, c2, c3],
        })
    }

    /// 单分量求值（六体可独立调用；卫兵状态独立起算）。
    pub fn evaluate(&self, edge: QuadEdge) -> f32 {
        self.evaluate_xy(edge, self.scale, self.scale)
    }

    /// 分轴定标单分量求值（X 轴用 `scale_x`，Y 轴用 `scale_y`）。
    pub fn evaluate_xy(&self, edge: QuadEdge, scale_x: f32, scale_y: f32) -> f32 {
        let mut guard = 0u32;
        self.eval_xy(&mut guard, edge, scale_x, scale_y)
    }

    /// 求值器单体转录（六体同构骨架，E-0222②）：① 重入卫兵——已置位返哨兵，
    /// 置位进入；② 显式锚查找（[`TEMPLATE_LOOKUP_VAS`] 语义：模板 id 序扫槽表、
    /// 槽空跳过、**求值哨兵落穿**继续下一 id——E-0222①）；③ 无显式锚→derive：
    /// 四边=[`edge_synth`]([`QuadEdge::mid`](), 对侧, ±尺寸)（X 走槽6 宽、Y 走
    /// 槽7 高；cef0/bc840 实参取负＝[`SIGN_MASK_VA`] 符号位翻转转录）；中列/
    /// 中行=[`mid_synth`](低侧, 高侧, +尺寸)；④ 清位返回。
    fn eval_xy(&self, guard: &mut u32, edge: QuadEdge, scale_x: f32, scale_y: f32) -> f32 {
        let bit = edge.guard_bit();
        if (*guard & bit) != 0 {
            return SENTINEL;
        }
        *guard |= bit;
        let mut value = self.explicit_lookup_xy(edge, scale_x, scale_y);
        if value == SENTINEL {
            let (factor, axis_scale) = if edge.is_x() {
                (self.width_factor, scale_x)
            } else {
                (self.height_factor, scale_y)
            };
            // 因子未提供（+0x58/+0x5c 未声明＝构造值 0）＝该轴 derive 不可求值。
            let Some(factor) = factor else {
                *guard &= !bit;
                return SENTINEL;
            };
            let size = extent(axis_scale, factor);
            value = match edge {
                QuadEdge::C1 | QuadEdge::C2 | QuadEdge::C3 | QuadEdge::C0 => {
                    let mid = self.eval_xy(guard, edge.mid(), scale_x, scale_y);
                    let opp = self.eval_xy(guard, edge.opposite(), scale_x, scale_y);
                    edge_synth(mid, opp, edge.derive_sign() * size)
                }
                QuadEdge::MidX | QuadEdge::MidY => {
                    let (lo, hi) = edge.derive_pair();
                    let a = self.eval_xy(guard, lo, scale_x, scale_y);
                    let b = self.eval_xy(guard, hi, scale_x, scale_y);
                    mid_synth(a, b, size)
                }
            };
        }
        *guard &= !bit;
        value
    }

    /// 显式锚查找（`FUN_6f0bcd10`/`FUN_6f0bcd80` 逐行转录，E-0222①）：按模板
    /// id 序扫 [`SlotQuadEval::slots`]；槽空跳过；命中槽按轴走 [`anchor_x`]/
    /// [`anchor_y`]（门=基线实现，槽8 恒 0=`Some(false)`）；**求值=哨兵落穿**
    /// 继续下一模板 id；全落穿返哨兵（derive 接管）。
    fn explicit_lookup_xy(&self, edge: QuadEdge, scale_x: f32, scale_y: f32) -> f32 {
        for slot in edge.template() {
            let Some(b) = self.slots.get(slot as usize).and_then(|s| s.as_ref()) else {
                continue;
            };
            let v = if edge.is_x() {
                anchor_x(b.anchor, b.offset[0], scale_x, b.relative, Some(false))
            } else {
                anchor_y(b.anchor, b.offset[1], scale_y, b.relative, Some(false))
            };
            if v != SENTINEL {
                return v;
            }
        }
        SENTINEL
    }
}

// ─────────────────────────
// 旧近似求解器（E-0222 前建模，存留兼容 frameui.rs 在途消费）
// ─────────────────────────

/// **已证伪标注（E-0222）**：本类型为 E-0143 时期近似模型——其显式锚匹配键=
/// [`AnchorBinding::anchor`]（SetPoint to），而 E-0222①③ 已证匹配键=**from 槽**
/// （own-edge 模板组）且 from≠to 为常态（MainMenu SP 链 from=2/to=8）。from≠to
/// 声明在本模型下不与原版语义对齐（E-0216 主菜单垂直重叠动因即此缺位）。
/// 字段形状冻结兼容 `render/frameui.rs` 在途消费（本刀不触该文件），迁移到
/// [`SlotQuadEval`] 归呈现消费窗；新消费禁用本类型。
///
/// 四分量求值输入（近似模型）：显式锚点表 + 宽高因子 + 尺度。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuadEval {
    pub anchors: Vec<AnchorBinding>,
    pub width_factor: Option<f32>,
    pub height_factor: Option<f32>,
    pub scale: f32,
}

impl QuadEval {
    /// （近似模型构造器；规范路径=[`SlotQuadEval::from_layout_inputs`]。）
    /// SetPoint 序列按声明序入锚点表，`anchor` 取 anchor_to——**与 E-0222③
    /// from/to 施加语义不符**（无 from 槽信息，见类型级证伪标注）。
    pub fn from_layout_inputs(
        inputs: &LayoutInputs,
        scale: f32,
        resolve: impl Fn(&str) -> Option<LayoutRect>,
    ) -> Self {
        let anchors = inputs
            .points
            .iter()
            .map(|p| AnchorBinding {
                anchor: p.anchor_to as u32,
                offset: [p.x as f32, p.y as f32],
                relative: resolve(&p.name),
            })
            .collect();
        Self {
            anchors,
            width_factor: inputs.width.map(|v| v as f32),
            height_factor: inputs.height.map(|v| v as f32),
            scale,
        }
    }

    /// （近似模型求解；规范路径=[`SlotQuadEval::solve`]。瀑布序照录，语义面=
    /// E-0143 时期「±尺寸最小闭合式」建模，含上列证伪标注。）
    pub fn solve(&self) -> Option<LayoutRect> {
        let mut guard = 0u32;
        let c1 = self.eval_edge(&mut guard, QuadEdge::C1);
        if c1 == SENTINEL {
            return None;
        }
        let c0 = self.eval_edge(&mut guard, QuadEdge::C0);
        if c0 == SENTINEL {
            return None;
        }
        let c3 = self.eval_edge(&mut guard, QuadEdge::C3);
        if c3 == SENTINEL {
            return None;
        }
        let c2 = self.eval_edge(&mut guard, QuadEdge::C2);
        if c2 == SENTINEL {
            return None;
        }
        Some(LayoutRect {
            c: [c0, c1, c2, c3],
        })
    }

    /// （近似模型单分量求值。）
    pub fn evaluate(&self, edge: QuadEdge) -> f32 {
        let mut guard = 0u32;
        self.eval_edge(&mut guard, edge)
    }

    /// 近似模型单体（E-0143 建模：显式锚匹配键=to；derive=对侧±尺寸最小闭合式，
    /// 无中列/中行反射/半尺寸支）。保留原实现不动（证伪面，见类型级标注）。
    fn eval_edge(&self, guard: &mut u32, edge: QuadEdge) -> f32 {
        let bit = edge.guard_bit();
        if (*guard & bit) != 0 {
            return SENTINEL;
        }
        *guard |= bit;
        let mut value = self.explicit_anchor(edge);
        if value == SENTINEL {
            let factor = if edge.is_x() {
                self.width_factor
            } else {
                self.height_factor
            };
            let Some(factor) = factor else {
                *guard &= !bit;
                return SENTINEL;
            };
            let size = extent(self.scale, factor);
            let opposite = self.eval_edge(guard, edge.opposite());
            value = if opposite == SENTINEL {
                SENTINEL
            } else {
                opposite + edge.derive_sign() * size
            };
        }
        *guard &= !bit;
        value
    }

    /// 近似模型显式锚查找（匹配键=to，已证伪面——原版匹配键=from 槽）。
    fn explicit_anchor(&self, edge: QuadEdge) -> f32 {
        for a in &self.anchors {
            if edge.template().contains(&a.anchor) {
                return if edge.is_x() {
                    anchor_x(a.anchor, a.offset[0], self.scale, a.relative, Some(false))
                } else {
                    anchor_y(a.anchor, a.offset[1], self.scale, a.relative, Some(false))
                };
            }
        }
        SENTINEL
    }
}
