//! 对局小地图换算纯核（E-0333 Q2／落码契约 H10–H15；HUD-W 纯消费写码，
//! 2026-12-05；零 REA job）。
//!
//! 纯 `f32` 数值核——每步运算单次舍入、次序照指令流（E-0333 ② 表；执行台
//! minimap-emu §1–§9 以有理数精确模型对真字节逐例逐位一致）。记 M(base) 为
//! `this+base` 处 3×3 矩阵的 9 元存储序（列主序 `m[3c+r]`）。
//!
//! - **H10 三叶**：矩阵乘 `FUN_6f1a8140`（[`mat_mul`]）、向量变换
//!   `FUN_6f0d0c20`（[`transform`]）、点累加变换 `FUN_6f1ab2d0`
//!   （[`PointBlock::accumulate`]）。
//! - **H11 两向换算**：世界→像素＝切片式 [`apply_xy`]（M(+0x750)）＋ping
//!   钳制域（[`ping_write`]，`FUN_6f393280` 片段）；相机目标→像素同式无钳
//!   （[`camera_target`]）；(u,v)→世界＝M(+0x72c) 式（[`uv_to_world`]）。
//! - **H12 视口四角**：半对角偏移与符号（[`viewport_corners`]）。
//! - **H13 alpha 脉冲**：周期折返与 `cvttss2si` 取低 8 位（[`alpha_pulse`]）。
//! - **H14 拖拽事件块**：八字段初值（[`DragEvent`]）。
//! - **H15 ctor**：渐变表 `T[i]=0xff−i`（[`gradient_table`]）与两容器长度 2
//!   （[`container_lengths`]）。
//!
//! **有意口径**：
//! - 切片式的第三项＝常数列直加（`addss xmm, [this+base+0x18]`，无乘）——
//!   [`apply_xy`] 照此；叶函数 `FUN_6f0d0c20` 的 z 项带乘（[`transform`]）。
//!   两者在 z=1.0 时对有限值与 ±0 逐位相同；NaN 载荷位型不在建模集
//!   （E-0333 未决⑧）。
//! - `cvttss2si` 按硬件语义先截断再判界（NaN／越界 ⇒ 整数不定值
//!   `0x80000000`）；探针对未截断值判界——验收集内两式同值。
//! - 取负＝`xorps` 符号掩码（[`neg`]：翻转符号位）。
//!
//! **阻塞分支（不落）**：基矩阵 +0x654／+0x678／+0x69c／+0x708／+0x6e4 的
//! 构建与合成段、事件 u／v 的产生方、地形图／单位点／视野遮罩绘制管线、
//! 相机视口地面多边形与裁剪、点击选取内部（E-0333 未决④）——本模块不造
//! 任何屏上 quad；矩阵与小地图像素界＝显式输入。其中基矩阵构建与合成段、
//! 点击体／相机移动体已由同日增补（Q-A，含勘误候选 K6 乘序）取证＝契约
//! C4–C5，**HUD-W2 已消费**＝[`base_matrix`]（`FUN_6f1a8330` 体未转录＝基
//! 构建体显式输入；合成段只有乘序式与操作数链钉值）；u／v 产生方、
//! `FUN_6f0d2370`、Draw 调用序执行台与绘制管线语义仍阻塞。
//!
//! 验收＝`tests/battle_hud_e0333.rs`（minimap-emu §1–§11；minimap-static
//! §1／§3／§4／§5 字节钉）＋`tests/battle_hud_e0333b.rs`（增补 minimap-emu
//! §1–§4；minimap-static §1–§4）＋`tests/battle_hud_e0333c.rs`（增补
//! HUD-EV3 Q4 转录级）。E-0259 旧读法勘正（K4）：`in_ECX[0x17e]` 等
//! dword 下标＝+0x5f8／+0x5fc／+0x1a0／+0x1b0，语义＝渐变表＋两容器长度，
//! 非「小地图尺寸域」。相机视口地面多边形 `FUN_6f0d2370`（E-0333 增补 Q4，
//! 8 顶点装配合同、变换核显式输入）＝本文件 [`viewport_poly`] 子模块——
//! [`viewport_corners`] 四角面是该多边形 Draw 消费（裁剪→min/max）的下游
//! 换算面，语义独立不互写。

/// 3 元向量（x, y, z）。
pub type Vec3 = [f32; 3];
/// 3×3 矩阵 9 元存储序（列主序：`m[3c+r]`＝第 c 列第 r 行）。
pub type Mat3 = [f32; 9];

/// 基矩阵构建、合成段乘序（K6）、点击体与相机移动体（增补 Q-A／契约 C4–C5；
/// HUD-W2 消费，2026-12-06）。
pub mod base_matrix;

/// 相机视口地面多边形（增补 HUD-EV3 Q4；HUD-W3 消费，2026-12-06——转录级、
/// 未对拍；变换核 `FUN_6f1abb40` 显式输入）。
pub mod viewport_poly;

/// 变换 ctx 构建五体真转录（增补 HUD-EV6 契约 F1；HUD-W7 消费，2026-12-07
/// ——E5/EV5 未决③闭合；远路四分量种子修面＋det 缺项照录）。
pub mod transform_ctx;

/// 派发链（增补 HUD-EV6 契约 F2；HUD-W7 消费，2026-12-07——EV5 未决①
/// 「u,v 产生方」闭合：vt 槽族表＋槽4 fire＋按下体全站＋路由器六码表＋
/// 归一化站＋世界换算双段边插值＋宿主门链）。
pub mod dispatch;

/// Draw 执行台面（增补 HUD-EV7 契约 G5；HUD-W8 消费，2026-12-08——门矩
/// 阵早退面＋四角片段差积式＋脉冲 11 向量＋通道写站点表＋pass1/pass2 真
/// 语义（K17）＋73 项调用序锚）。
pub mod draw;

/// Update 站与重建触发（增补 HUD-EV11 面 A；R340 消费，2026-12-14——vt
/// 写站恰 2＋时钟上钳 2.0f＋重建门 `[+0x1cc]==0→[vt+0xe4]`＋ping 环生命
/// 周期步；ClickEvent ctor 单源=`dispatch::ClickEventBlock`）。
pub mod update_chain;

/// 点击→相机平移目标组合层（§Q2② M(+0x72c) 直算式；HUD-MINIMAP-CLICK-W
/// R351 消费——norm→click_world；NormBox/m72c=显式输入沿留）。
pub mod click_route;

/// NormBox/m72c 真供给层（E-0333 增补 MINIMAP-NORMBOX-EV2 §A1/A2/A4；DOTA-NORMBOX-W
/// R469 消费——锚点解算箱＋A4 单位域矩阵组合＋OS 域臂；推演值标注沿守）。
pub mod normbox_supply;

/// 小地图左键交互运行态（按下捕获／拖动连续求目标／释放与取消；显式供给
/// 局部域矩阵，矩阵缺席＝结构化不派发。MINIMAP-RUNTIME-W R652 消费）。
pub mod interaction;

/// 小地图动态内容供给模型（组点/可见性门/视口覆盖框/地图信号；矩阵供给缺
/// 口＝屏上像素发射结构化不造。MINIMAP-CONTENT-W 2026-12-22 消费）。
pub mod content;

// ─────────────────────────
// 引擎锚（E-0333 ②／③；minimap-static §3 逐地址引证）
// ─────────────────────────

/// 矩阵乘体 `FUN_6f1a8140`（ecx=dst, edx=B, 栈参 A；ret 4）。
pub const MATMUL_VA: u32 = 0x6f1a_8140;
/// 向量变换体 `FUN_6f0d0c20`（ecx=out, edx=v, 栈参 M；ret 4）。
pub const VECXFM_VA: u32 = 0x6f0d_0c20;
/// 点累加变换体 `FUN_6f1ab2d0`（ecx=状态块, 栈参 p；ret 4）。
pub const W2S_VA: u32 = 0x6f1a_b2d0;
/// 点累加状态块：基矩阵 `+0..+0x20`。
pub const W2S_BASIS_OFF: usize = 0x0;
/// 点累加状态块：累加器三元 `+0x24..+0x30`。
pub const W2S_ACC_OFF: usize = 0x24;
/// 点累加状态块：`+0x34` 哨兵（体不触）。
pub const W2S_SENTINEL_OFF: usize = 0x34;

/// 世界→小地图像素矩阵 `M(+0x750)`。
pub const M_PING_OFF: usize = 0x750;
/// 小地图→世界矩阵 `M(+0x72c)`（按下／拖拽）。
pub const M_CLICK_OFF: usize = 0x72c;

/// ping 写入体 `FUN_6f393280`（E8 调用站宿主恰四：PingMinimap／
/// PingMinimapEx／`FUN_6f2511d0`／`FUN_6f35a010`）。
pub const PING_WRITE_VA: u32 = 0x6f39_3280;
/// ping 写入切片（起址含、止址不含——止于置活动位前）。
pub const PING_SLICE: (u32, u32) = (0x6f39_32de, 0x6f39_33d6);
/// px 下界 `[+0x648]`。
pub const PX_LO_OFF: usize = 0x648;
/// px 上界 `[+0x650]`。
pub const PX_HI_OFF: usize = 0x650;
/// py 下界 `[+0x644]`。
pub const PY_LO_OFF: usize = 0x644;
/// py 上界 `[+0x64c]`。
pub const PY_HI_OFF: usize = 0x64c;
/// ping 环表槽长 `×0x28`。
pub const PING_SLOT_STRIDE: usize = 0x28;
/// 槽内 x（`+8`）。
pub const PING_SLOT_X_OFF: usize = 0x8;
/// 槽内 y（`+0xc`）。
pub const PING_SLOT_Y_OFF: usize = 0xc;
/// 槽内第三输出（`+0x10`，存后清 0）。
pub const PING_SLOT_Z_OFF: usize = 0x10;

/// Draw 体 `FUN_6f3a3120`（vt `0x6f99244c` +0x30）。
pub const DRAW_VA: u32 = 0x6f3a_3120;
/// 相机目标→像素切片（止于 call `0x6f0e3a00` 前）。
pub const CAM_SLICE: (u32, u32) = (0x6f3a_3220, 0x6f3a_32ba);
/// 视口矩形四角偏移切片（止于 call `0x6f0e38e0` 前）。
pub const VIEW_SLICE: (u32, u32) = (0x6f3a_34b5, 0x6f3a_361f);
/// 视口四角偏移存储槽 `[+0x584]／[+0x590]／[+0x59c]／[+0x5a8]`。
pub const VIEW_CORNERS_OFF: [usize; 4] = [0x584, 0x590, 0x59c, 0x5a8];

/// 按下体 `FUN_6f3a2e10`（vt +0x38）。
pub const PRESS_VA: u32 = 0x6f3a_2e10;
/// 按下切片（止于 call `0x6f383100` 前）。
pub const PRESS_SLICE: (u32, u32) = (0x6f3a_2ebf, 0x6f3a_2f18);
/// 拖拽体 `FUN_6f3a2fa0`（vt +0x40）。
pub const DRAG_VA: u32 = 0x6f3a_2fa0;
/// 拖拽切片（止于虚派发前）。
pub const DRAG_SLICE: (u32, u32) = (0x6f3a_301b, 0x6f3a_3099);
/// 事件对象 u 字段 `[evt+0x24]`（产生方未证）。
pub const EVENT_U_OFF: usize = 0x24;
/// 事件对象 v 字段 `[evt+0x28]`（产生方未证）。
pub const EVENT_V_OFF: usize = 0x28;
/// 拖拽中按钮 `[this+0x60c]`。
pub const DRAG_BUTTON_OFF: usize = 0x60c;
/// `CMinimapDragEvent` 虚表。
pub const DRAG_EVENT_VT: u32 = 0x6f99_2578;
/// 拖拽事件码（事件块 `+8`）。
pub const DRAG_EVENT_CODE: u32 = 0x0001_0065;

/// alpha 脉冲切片（止于写色 `[esp]` 前）。
pub const ALPHA_SLICE: (u32, u32) = (0x6f3a_377d, 0x6f3a_37ca);
/// 脉冲时钟 `[this+0x404]`（Update `[+0x404]+=dt`）。
pub const PULSE_TIME_OFF: usize = 0x404;
/// 脉冲周期 T `[0x6fb69bac]`（.data；像内 1.0f，运行期值未证）。
pub const PULSE_PERIOD_VA: u32 = 0x6fb6_9bac;
/// 像内周期值。
pub const PULSE_PERIOD_IMAGE: f32 = 1.0;
/// 常量 2.0 `[0x6f95ad98]`。
pub const CONST_TWO_VA: u32 = 0x6f95_ad98;
/// 常量 127.0 `[0x6f9641c0]`。
pub const CONST_127_VA: u32 = 0x6f96_41c0;
/// 常量 128.0 `[0x6f95d80c]`。
pub const CONST_128_VA: u32 = 0x6f95_d80c;
/// 常量 0.5 `[0x6f950d88]`（视口半对角）。
pub const CONST_HALF_VA: u32 = 0x6f95_0d88;
/// 符号掩码 `[0x6f95a590]`（−0.0）。
pub const SIGN_MASK_VA: u32 = 0x6f95_a590;

/// ctor `FUN_6f382140`（vt 写站 `0x6f382178`；唯一调用站 `0x6f34aa1d`）。
pub const CTOR_VA: u32 = 0x6f38_2140;
/// CMinimap 虚表。
pub const VT: u32 = 0x6f99_244c;
/// 渐变表填充切片（止于 `mov edx,2`）。
pub const GRADIENT_SLICE: (u32, u32) = (0x6f38_2ed1, 0x6f38_2eec);
/// 渐变表长度字 `[this+0x5f8]`（E-0259 `in_ECX[0x17e]`）。
pub const GRADIENT_LEN_OFF: usize = 0x5f8;
/// 渐变表指针 `[this+0x5fc]`（E-0259 `in_ECX[0x17f]`）。
pub const GRADIENT_PTR_OFF: usize = 0x5fc;
/// 渐变表项数。
pub const GRADIENT_LEN: usize = 0x100;
/// 两容器基址 `[this+0x19c]`／`[this+0x1ac]`（E-0259 `0x68`／`0x6c`）。
pub const CONTAINER_BASE_OFF: [usize; 2] = [0x19c, 0x1ac];
/// 容器长度字（基址 +4）。
pub const CONTAINER_LEN_SLOT: usize = 4;
/// 两容器长度初值。
pub const CONTAINER_LENGTH: u32 = 2;
/// 两容器长度写入切片。
pub const CONTAINER_SLICES: [(u32, u32); 2] =
    [(0x6f38_2f27, 0x6f38_2f34), (0x6f38_2feb, 0x6f38_2ff8)];

// ─────────────────────────
// H10 三叶
// ─────────────────────────

/// `xorps`／`subss` 取负语义：翻转符号位（+0.0→−0.0）。
pub fn neg(x: f32) -> f32 {
    f32::from_bits(x.to_bits() ^ 0x8000_0000)
}

/// 矩阵乘 `FUN_6f1a8140`：3×3 列主序 `C=A×B`——
/// `C[3c+r] = ((A[r]·B[3c] + A[3+r]·B[3c+1]) + A[6+r]·B[3c+2])`。
pub fn mat_mul(a: &Mat3, b: &Mat3) -> Mat3 {
    std::array::from_fn(|i| {
        let (c, r) = (i / 3, i % 3);
        (a[r] * b[3 * c] + a[3 + r] * b[3 * c + 1]) + a[6 + r] * b[3 * c + 2]
    })
}

/// 向量变换 `FUN_6f0d0c20`：`out[r] = ((v.x·m[r] + v.y·m[3+r]) + v.z·m[6+r])`。
pub fn transform(m: &Mat3, v: &Vec3) -> Vec3 {
    std::array::from_fn(|r| (v[0] * m[r] + v[1] * m[3 + r]) + v[2] * m[6 + r])
}

/// 切片同构式（ping／相机目标／视口）：`out[r] = ((x·m[r] + y·m[3+r]) + m[6+r])`
/// ——第三项＝常数列直加（无乘）。
pub fn apply_xy(m: &Mat3, x: f32, y: f32) -> Vec3 {
    std::array::from_fn(|r| (x * m[r] + y * m[3 + r]) + m[6 + r])
}

/// 点累加状态块 `FUN_6f1ab2d0`（0x40 字节：基矩阵 `+0..+0x20`、累加器
/// `+0x24..+0x30`、其余字不触——`+0x34` 哨兵）。
pub const W2S_BLOCK_WORDS: usize = 0x40 / 4;

/// 点累加变换状态块（dword 视图；下标＝字节偏移 /4）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointBlock {
    /// 状态块 16 个 dword。
    pub words: [f32; W2S_BLOCK_WORDS],
}

impl PointBlock {
    /// 基矩阵 b（`+0..+0x20`）。
    pub fn basis(&self) -> &Mat3 {
        self.words[W2S_BASIS_OFF / 4..W2S_BASIS_OFF / 4 + 9]
            .try_into()
            .expect("基矩阵 9 元")
    }

    /// 累加器三元（`+0x24+r·4`）。
    pub fn acc(&self) -> &Vec3 {
        self.words[W2S_ACC_OFF / 4..W2S_ACC_OFF / 4 + 3]
            .try_into()
            .expect("累加器 3 元")
    }

    /// `acc[0x24+r·4] = acc + ((p.x·b[r] + p.y·b[3+r]) + p.z·b[6+r])`；基矩阵与
    /// 累加器以外的字不触。
    pub fn accumulate(&mut self, p: &Vec3) {
        for (r, v) in transform(self.basis(), p).into_iter().enumerate() {
            self.words[W2S_ACC_OFF / 4 + r] += v;
        }
    }
}

// ─────────────────────────
// H11 两向换算
// ─────────────────────────

/// `comiss lo,v；ja→lo；comiss v,hi；jbe→v`（无序亦走 jbe）；否则 hi。
pub fn clamp(v: f32, lo: f32, hi: f32) -> f32 {
    if lo > v {
        lo
    } else if v <= hi || v.is_nan() || hi.is_nan() {
        v
    } else {
        hi
    }
}

/// ping 环表槽终态（`×0x28` 槽：`+8`／`+0xc`／`+0x10`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PingSlot {
    /// 钳后 x（`+8`）。
    pub x: f32,
    /// 钳后 y（`+0xc`）。
    pub y: f32,
    /// 第三输出（`+0x10`；存 pz 后清 0）。
    pub z: f32,
}

/// ping 写入切片 `0x6f3932de..0x6f3933d6` 的可观察面。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PingWrite {
    /// 未钳三元（槽 `+8`／`+0xc` 先存此值、`+0x10` 先存 pz）。
    pub unclamped: Vec3,
    /// 槽终态（钳后覆写、第三输出清 0）。
    pub slot: PingSlot,
    /// 帧槽 `[ebp+0x10]`（置 1.0f）。
    pub frame_flag: f32,
}

/// 世界→像素＋钳制：`(px,py,pz)=apply(M(+0x750),x,y)`；
/// `px=clamp(px,[+0x648],[+0x650])`、`py=clamp(py,[+0x644],[+0x64c])`。
pub fn ping_write(
    m: &Mat3,
    x: f32,
    y: f32,
    px_lo: f32,
    px_hi: f32,
    py_lo: f32,
    py_hi: f32,
) -> PingWrite {
    let p = apply_xy(m, x, y);
    let (px, py) = (clamp(p[0], px_lo, px_hi), clamp(p[1], py_lo, py_hi));
    PingWrite {
        unclamped: p,
        slot: PingSlot {
            x: px,
            y: py,
            z: 0.0,
        },
        frame_flag: 1.0,
    }
}

/// 相机目标→像素（Draw 片段）：同式无钳制（输入不被改写）。
pub fn camera_target(m: &Mat3, x: f32, y: f32) -> Vec3 {
    apply_xy(m, x, y)
}

/// (u,v)→世界（`m=M(+0x72c)`）：`wx = ((v·m[3] + u·m[0]) + m[6])`、
/// `wy = ((u·m[1] + v·m[4]) + m[7])`；无取整无钳制。
pub fn uv_to_world(m: &Mat3, u: f32, v: f32) -> (f32, f32) {
    let wx = (v * m[3] + u * m[0]) + m[6];
    let wy = (u * m[1] + v * m[4]) + m[7];
    (wx, wy)
}

// ─────────────────────────
// H12 视口四角
// ─────────────────────────

/// 视口矩形四角偏移：c1／c2＝两对角经 M(+0x750)；`hdx=(c2.x−c1.x)·0.5`、
/// `hdy=(c2.y−c1.y)·0.5`；`[+0x584]=(−hdx,hdy,0)`、`[+0x590]=(−hdx,−hdy,0)`、
/// `[+0x59c]=(hdx,hdy,0)`、`[+0x5a8]=(hdx,−hdy,0)`（负号＝符号掩码）。
pub fn viewport_corners(m: &Mat3, x1: f32, y1: f32, x2: f32, y2: f32) -> [Vec3; 4] {
    let c1 = apply_xy(m, x1, y1);
    let c2 = apply_xy(m, x2, y2);
    let (hdx, hdy) = ((c2[0] - c1[0]) * 0.5, (c2[1] - c1[1]) * 0.5);
    [
        [neg(hdx), hdy, 0.0],
        [neg(hdx), neg(hdy), 0.0],
        [hdx, hdy, 0.0],
        [hdx, neg(hdy), 0.0],
    ]
}

// ─────────────────────────
// H14 拖拽事件块
// ─────────────────────────

/// `CMinimapDragEvent` 事件块八字段（`[ebp−0x28..−4]`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DragEvent {
    /// 虚表 `0x6f992578`。
    pub vt: u32,
    /// `+4`。
    pub pad4: u32,
    /// `+8`＝`0x10065`。
    pub code: u32,
    /// `+0xc`。
    pub pad_c: u32,
    /// `+0x10`＝拖拽中按钮 `[+0x60c]`。
    pub button: u32,
    /// `+0x14`＝wx。
    pub wx: f32,
    /// `+0x18`＝wy。
    pub wy: f32,
    /// `[ebp−4]`。
    pub tail: u32,
}

impl DragEvent {
    /// 八字（浮点按位型）。
    pub fn words(&self) -> [u32; 8] {
        [
            self.vt,
            self.pad4,
            self.code,
            self.pad_c,
            self.button,
            self.wx.to_bits(),
            self.wy.to_bits(),
            self.tail,
        ]
    }
}

/// 拖拽片段：同 (u,v)→世界式＋事件块填充（`[ebp−0x24]`／`[ebp−0x1c]`／
/// `[ebp−4]`＝0）。
pub fn drag_event(m: &Mat3, u: f32, v: f32, button: u32) -> DragEvent {
    let (wx, wy) = uv_to_world(m, u, v);
    DragEvent {
        vt: DRAG_EVENT_VT,
        pad4: 0,
        code: DRAG_EVENT_CODE,
        pad_c: 0,
        button,
        wx,
        wy,
        tail: 0,
    }
}

// ─────────────────────────
// H13 alpha 脉冲
// ─────────────────────────

/// `cvttss2si r32`：向零截断；NaN／越界 ⇒ 整数不定值 `0x80000000`。
pub fn cvttss2si(x: f32) -> u32 {
    const LO: f32 = -2147483648.0;
    const HI: f32 = 2147483648.0;
    if x.is_nan() {
        return 0x8000_0000;
    }
    let t = x.trunc();
    if (LO..HI).contains(&t) {
        t as i32 as u32
    } else {
        0x8000_0000
    }
}

/// alpha 字节：`t′ = (t ≤ T) ? t : 2.0f − t`（无序亦走此支）；
/// `alpha = cvttss2si(t′/T·127.0f + 128.0f)` 取低 8 位。
pub fn alpha_byte(t: f32, period: f32) -> u8 {
    let tp = if t <= period || t.is_nan() || period.is_nan() {
        t
    } else {
        2.0 - t
    };
    let q = (tp / period * 127.0) + 128.0;
    (cvttss2si(q) & 0xff) as u8
}

/// alpha 脉冲色值：`alpha << 24`。
pub fn alpha_pulse(t: f32, period: f32) -> u32 {
    (alpha_byte(t, period) as u32) << 24
}

// ─────────────────────────
// H15 ctor 渐变表与容器长度
// ─────────────────────────

/// 渐变表填充片段：`表[i] = 0xff − i`，i=0..0xff；表外一字不写。`table`
/// 短于 256 项 ⇒ 不写返 `false`。
pub fn gradient_table(table: &mut [u32]) -> bool {
    let Some(head) = table.get_mut(..GRADIENT_LEN) else {
        return false;
    };
    for (i, slot) in head.iter_mut().enumerate() {
        *slot = 0xff - i as u32;
    }
    true
}

/// 循环尾 `edx`。
pub const GRADIENT_LOOP_COUNT: u32 = 0x100;

/// 两处容器长度写：`lea eax,[this+0x19c]`／`[this+0x1ac]` 后 `[eax+4]=2` ⇒
/// `[+0x1a0]=2`、`[+0x1b0]=2`；邻槽不动。`obj`＝this 起 dword 视图。
pub fn container_lengths(obj: &mut [u32]) {
    for base in CONTAINER_BASE_OFF {
        if let Some(slot) = obj.get_mut((base + CONTAINER_LEN_SLOT) / 4) {
            *slot = CONTAINER_LENGTH;
        }
    }
}
