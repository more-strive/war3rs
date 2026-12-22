//! 小地图基矩阵构建、合成段乘序、点击体与相机移动体（E-0333 增补 Q-A／契约
//! C4–C5＋勘误候选 K6 消费；HUD-W2 纯消费写码窗，2026-12-06；零 REA job）。
//!
//! - **基矩阵构建 `FUN_6f0d3340`**（14 条薄壳；minimap-emu §1–§2）：
//!   ①`FUN_6f1a85a0(ecx=相机状态)`→st0＝f（**五项式**，float32 逐步舍入——
//!   [`scalar_f`]，字段 @+0x00/+04/+08/+0c/+10/+14/+18/+1c/+20）；②`fstp [esp]`
//!   把 f 传 `FUN_6f1a9110(out, ctx, f)`：该体调用 `FUN_6f1a8330`（68 条）生成
//!   九个余因子，再按 `1.0f/f` 缩放。余因子逐式见 [`basis_cofactors`]，完整
//!   `FUN_6f0d3340` 面见 [`base_matrix_from_state`]。
//! - **合成段乘序（K6）**（minimap-static §2 操作数设定链 19 站字节级定谳；
//!   `FUN_6f1a8140` 的 C=A×B 语义＝E-0333 H10 执行台）：三处
//!   `FUN_6f0d3340` 结果落位 +0x678／+0x6c0／+0x708 后五次乘链——
//!   `M(+0x72c)=M(+0x6e4)×(M(+0x6c0)×M(+0x678))`、`M(+0x750)=M(+0x69c)×
//!   M(+0x708)`、`M(+0x774)=M(+0x654)×M(+0x750)`、**`M(+0x798)=S×M(+0x708)`
//!   （K6：对 §Q2⑤「M(+0x708)×S」的乘序更正）**。合成段只有字节级静态定谳——
//!   本模块落乘序式与操作数链钉值（套件 `SITE_PINS`）；
//!   S＝对角块@[ebp−0x120]（`[+0x20c,+0x210,ebp−0x78,ebp−0x4c]`×256.0，
//!   8 字节步距块，乘数常量 `0x6f994ed0`＝256.0）——块布局只有字节引证，
//!   以显式输入 [`CompositeInput::s`] 承载。
//! - **点击体 `FUN_6f3a4aa0`**（emu §3）：`[evt+0x10]==1` ⇒
//!   `FUN_6f3a76d0(ecx=this, &{[evt+0x14],[evt+0x18],0})`（世界点选取；坐标已由
//!   `FUN_6f383100` 构造时换算为世界值）；恒跑刷新链 `FUN_6f398520(this)`→
//!   `FUN_6f356e50(cam)`（UI 刷新原语，全镜像 63 站、点击体内 2 站
//!   0x6f3a4adf/0x6f3a4e25）。
//! - **相机移动体 `FUN_6f3a0250`**（emu §4）：`[evt+8]==0x10065` ⇒
//!   `FUN_6f398520(this)`→`FUN_6f34daa0`（PanCameraTo）`(cam, [evt+0x14],
//!   [evt+0x18])` 返 1；`==0x50064` ⇒ 尾跳 `FUN_6f3a54f0(evt)` 返 1；否则返 0
//!   无调用。
//! - **事件构造体**（minimap-static §4）：`FUN_6f383100`（ClickEvent，vt
//!   `0x6f99256c`）/`FUN_6f383130`（DragEvent，vt `0x6f992578`）——两虚表
//!   dword 引用各恰一（构造体域）。
//!
//! **仍阻塞（不落）**：u,v 产生方与布局帧树派发者、`FUN_6f0d2370` 转录与裁剪
//! 语义（308 条钉）、Draw 调用序执行台、地形图/单位点/视野遮罩绘制管线。
//!
//! 验收＝`tests/battle_hud_e0333b.rs`（minimap-emu §1–§4；minimap-static §1–§4）。

use super::{mat_mul, neg, Mat3};

/// 基矩阵薄壳 `FUN_6f0d3340`。
pub const SHELL_VA: u32 = 0x6f0d_3340;
/// f 标量式 `FUN_6f1a85a0`（st0 返回）。
pub const SCALAR_VA: u32 = 0x6f1a_85a0;
/// 基×(1.0f/f) 体 `FUN_6f1a9110`。
pub const SCALE_VA: u32 = 0x6f1a_9110;
/// 基构建体 `FUN_6f1a8330`（68 条逐指令转录）。
pub const BASIS_VA: u32 = 0x6f1a_8330;
/// −0.0 符号掩码 `0x6f95a590`（基构建体内）。
pub const SIGN_MASK_VA: u32 = 0x6f95_a590;
/// 视口地面多边形 `FUN_6f0d2370`（308 条钉 `3e13f98337a8dc7b`；转录沿留）。
pub const POLY_VA: u32 = 0x6f0d_2370;

/// 点击体 `FUN_6f3a4aa0`。
pub const CLICK_VA: u32 = 0x6f3a_4aa0;
/// 世界点选取 `FUN_6f3a76d0`（E8 调用站 5，含点击体）。
pub const PICK_VA: u32 = 0x6f3a_76d0;
/// 当前相机取用 `FUN_6f398520`。
pub const CURRENT_CAM_VA: u32 = 0x6f39_8520;
/// UI 刷新原语 `FUN_6f356e50`（全镜像 63 站）。
pub const REFRESH_VA: u32 = 0x6f35_6e50;
/// 相机移动体 `FUN_6f3a0250`。
pub const CAM_MOVE_VA: u32 = 0x6f3a_0250;
/// PanCameraTo `FUN_6f34daa0`。
pub const PAN_VA: u32 = 0x6f34_daa0;
/// 相机移动体尾跳目标 `FUN_6f3a54f0`。
pub const PAN_TAIL_VA: u32 = 0x6f3a_54f0;
/// ClickEvent 虚表。
pub const EVT_CLICK_VT: u32 = 0x6f99_256c;
/// DragEvent 虚表。
pub const EVT_DRAG_VT: u32 = 0x6f99_2578;
/// ClickEvent 构造体 `FUN_6f383100`。
pub const EVT_CLICK_CTOR_VA: u32 = 0x6f38_3100;
/// DragEvent 构造体 `FUN_6f383130`。
pub const EVT_DRAG_CTOR_VA: u32 = 0x6f38_3130;

/// 事件坐标字段 `[evt+0x14]`（wx；构造时已换算为世界值）。
pub const EVT_WX_OFF: usize = 0x14;
/// 事件坐标字段 `[evt+0x18]`（wy）。
pub const EVT_WY_OFF: usize = 0x18;
/// 点击事件按钮 `[evt+0x10]`（左键门＝1）。
pub const EVT_BTN_OFF: usize = 0x10;
/// 相机移动事件码 `[evt+8]`：拖拽（PanCameraTo）。
pub const EVT_CODE_PAN: u32 = 0x0001_0065;
/// 相机移动事件码：尾跳。
pub const EVT_CODE_TAIL: u32 = 0x0005_0064;

/// 相机状态 9 字段（`@+0x00/+04/+08/+0c/+10/+14/+18/+1c/+20`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraState(pub [f32; 9]);

/// f 标量五项式 `FUN_6f1a85a0`（float32 逐步舍入，指令序一一转录）：
/// `t1=[c0]·[c10]·[c20]；t2=[c4]·[c14]·[c18]；t3=[c8]·[c10]·[c18]；
/// t4=[cC]·[c4]·[c20]；t5=[c0]·[c14]·[c1C]；acc=t1；acc+=t2；acc−=t3；acc−=t4；
/// acc−=t5`。
pub fn scalar_f(c: &CameraState) -> f32 {
    let f = |off: usize| c.0[off / 4];
    let t1 = (f(0x00) * f(0x10)) * f(0x20);
    let t2 = (f(0x04) * f(0x14)) * f(0x18);
    let t3 = (f(0x08) * f(0x10)) * f(0x18);
    let t4 = (f(0x0c) * f(0x04)) * f(0x20);
    let t5 = (f(0x00) * f(0x14)) * f(0x1c);
    let acc = t1 + t2;
    let acc = acc - t3;
    let acc = acc - t4;
    acc - t5
}

/// `FUN_6f1a9110`＝基 9 元×`1.0f/f`（`divss` 单次舍入 w，`mulps` 逐元单次舍入）。
pub fn basis_scaled(basis: &Mat3, f: f32) -> Mat3 {
    let w = 1.0f32 / f;
    basis.map(|x| x * w)
}

/// 薄壳调用记录面。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BaseOp {
    /// ①`FUN_6f1a85a0(ctx)`→f。
    Scalar,
    /// ②`FUN_6f1a8330(ctx)` 九余因子输出。
    Basis,
    /// ③`FUN_6f1a9110(out, ctx, f)`：余因子矩阵×`1.0f/f`。
    Scale,
}

/// `FUN_6f1a8330` 的九个余因子输出，按状态字段偏移和指令次序逐项计算：
/// `[c10*c20-c14*c1c, -(c4*c20-c8*c1c), c4*c14-c8*c10,
/// -(cc*c20-c18*c14), c0*c20-c18*c8, -(c0*c14-cc*c8),
/// cc*c1c-c18*c10, -(c0*c1c-c18*c4), c0*c10-cc*c4]`。
pub fn basis_cofactors(c: &CameraState) -> Mat3 {
    let [c0, c4, c8, cc, c10, c14, c18, c1c, c20] = c.0;
    let a0 = c10 * c20 - c14 * c1c;
    let a1 = neg(c4 * c20 - c8 * c1c);
    let a2 = c4 * c14 - c8 * c10;
    let a3 = neg(cc * c20 - c18 * c14);
    let a4 = c0 * c20 - c18 * c8;
    let a5 = neg(c0 * c14 - cc * c8);
    let a6 = cc * c14 - c18 * c10;
    let a7 = neg(c0 * c1c - c18 * c4);
    let a8 = c0 * c10 - cc * c4;
    [a0, a1, a2, a3, a4, a5, a6, a7, a8]
}

/// `FUN_6f0d3340(out, ctx)`：f＝[`scalar_f`]，先构建余因子矩阵再逐元缩放。
pub fn base_matrix_from_state(ctx: &CameraState, ops: &mut Vec<BaseOp>) -> Mat3 {
    ops.push(BaseOp::Scalar);
    let f = scalar_f(ctx);
    ops.push(BaseOp::Basis);
    let basis = basis_cofactors(ctx);
    ops.push(BaseOp::Scale);
    basis_scaled(&basis, f)
}

fn base_matrix_value(ctx: &CameraState) -> Mat3 {
    let f = scalar_f(ctx);
    let basis = basis_cofactors(ctx);
    basis_scaled(&basis, f)
}

/// 兼容显式基输入的缩放薄壳；新调用优先使用 [`base_matrix_from_state`]。
pub fn base_matrix(basis: &Mat3, ctx: &CameraState, ops: &mut Vec<BaseOp>) -> Mat3 {
    ops.push(BaseOp::Scalar);
    let f = scalar_f(ctx);
    ops.push(BaseOp::Scale);
    basis_scaled(basis, f)
}

/// 合成段矩阵槽（CMinimap `+` 偏移；栈暂存两处为字节引证址）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    /// `+0x654`（合成段输入）。
    M654,
    /// `+0x678`（第一 `FUN_6f0d3340` 落位）。
    M678,
    /// `+0x69c`（合成段输入）。
    M69c,
    /// `+0x6c0`（第二落位）。
    M6c0,
    /// `+0x6e4`（合成段输入）。
    M6e4,
    /// `+0x708`（第三落位）。
    M708,
    /// `+0x72c`＝M(0x6e4)×(M(0x6c0)×M(0x678))。
    M72c,
    /// `+0x750`＝M(0x69c)×M(0x708)。
    M750,
    /// `+0x774`＝M(0x654)×M(0x750)。
    M774,
    /// `+0x798`＝S×M(0x708)（K6 乘序）。
    M798,
    /// 乘链①积暂存 `[ebp−0x154]`。
    Temp,
    /// S 对角块 `[ebp−0x120]`。
    SDiag,
}

/// 合成段输入（三处 `FUN_6f0d3340` 落位产物与三张在档矩阵、S 对角块——全部
/// 显式输入；S 块布局只有字节引证，不造构造式）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CompositeInput<'a> {
    /// `M(+0x654)`。
    pub m654: &'a Mat3,
    /// `M(+0x678)`（第一落位）。
    pub m678: &'a Mat3,
    /// `M(+0x69c)`。
    pub m69c: &'a Mat3,
    /// `M(+0x6c0)`（第二落位）。
    pub m6c0: &'a Mat3,
    /// `M(+0x6e4)`。
    pub m6e4: &'a Mat3,
    /// `M(+0x708)`（第三落位）。
    pub m708: &'a Mat3,
    /// S＝对角块@[ebp−0x120]（`[+0x20c,+0x210,ebp−0x78,ebp−0x4c]`×256.0）。
    pub s: &'a Mat3,
}

/// 一次矩阵乘链步（乘序字节级定谳的面；`FUN_6f1a8140`＝C=A×B）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MulStep {
    /// A 操作数（栈参）。
    pub a: Slot,
    /// B 操作数（edx）。
    pub b: Slot,
    /// 积落位。
    pub dst: Slot,
}

/// 合成段乘链五步（K6：第五步 A＝S 对角块、B＝M(+0x708)；①②的 A 顺序＝
/// 操作数设定链 0x6f39acc3/acc4 push＋0x6f39acd2 lea 的栈参链式）。
pub const MUL_CHAIN: [MulStep; 5] = [
    MulStep {
        a: Slot::M6c0,
        b: Slot::M678,
        dst: Slot::Temp,
    }, // ①M(0x6c0)×M(0x678)→[ebp−0x154]
    MulStep {
        a: Slot::M6e4,
        b: Slot::Temp,
        dst: Slot::M72c,
    }, // ②A=①留下的栈参 →+0x72c
    MulStep {
        a: Slot::M69c,
        b: Slot::M708,
        dst: Slot::M750,
    }, // ③→+0x750
    MulStep {
        a: Slot::M654,
        b: Slot::M750,
        dst: Slot::M774,
    }, // ④→+0x774
    MulStep {
        a: Slot::SDiag,
        b: Slot::M708,
        dst: Slot::M798,
    }, // ⑤S×M(0x708)→+0x798（K6）
];

/// S 对角乘数常量单元 `0x6f994ed0`（256.0）。
pub const S_SCALE_CONST_VA: u32 = 0x6f99_4ed0;
/// S 对角源字段（`[+0x20c,+0x210,ebp−0x78,ebp−0x4c]`——8 字节步距块 @ebp−0x120；
/// 只有字节引证，不落构造式）。
pub const S_DIAGONAL_SOURCES: [&str; 4] = ["+0x20c", "+0x210", "ebp-0x78", "ebp-0x4c"];

/// E-0333 EV59：重建前已存在的三块矩阵。保留本段未写入的元素。
pub struct RebuildSlots {
    /// 三路首输入 `+0x654`。
    pub m654: Mat3,
    /// 第一构建输出 `+0x678`。
    pub m678: Mat3,
    /// 三路第二输入 `+0x69c`。
    pub m69c: Mat3,
    /// 第二构建输出 `+0x6c0`。
    pub m6c0: Mat3,
    /// 三路第三输入 `+0x6e4`。
    pub m6e4: Mat3,
    /// 第三构建输出 `+0x708`。
    pub m708: Mat3,
}

impl RebuildSlots {
    /// `FUN_6f39a680` 三路 `FUN_6f0d3340` 构建：输入 `+0x654/+0x69c/+0x6e4`
    /// 分别写到 `+0x678/+0x6c0/+0x708`。
    pub fn rebuild_basis_matrices(&mut self) -> [Mat3; 3] {
        let states = [
            CameraState(self.m654),
            CameraState(self.m69c),
            CameraState(self.m6e4),
        ];
        let built = states.map(|state| base_matrix_value(&state));
        self.m678 = built[0];
        self.m6c0 = built[1];
        self.m708 = built[2];
        built
    }

    /// 重建三路基矩阵后，复用既有 K6 五步乘链生成四个组合结果。
    pub fn rebuild_and_composite(&mut self, s: &Mat3) -> [(Slot, Mat3); 4] {
        self.rebuild_basis_matrices();
        composite(&CompositeInput {
            m654: &self.m654,
            m678: &self.m678,
            m69c: &self.m69c,
            m6c0: &self.m6c0,
            m6e4: &self.m6e4,
            m708: &self.m708,
            s,
        })
    }

    /// 6f39ab0d..6f39ac28。返回 +20c/+210 的宽高比。
    /// origin 按 +16c、+168 排列，translation 按栈 -d4、-d8 排列。
    pub fn update_layout(
        &mut self,
        [w, h]: [f32; 2],
        [vw, vh]: [f32; 2],
        origin: [f32; 2],
        translation: [f32; 2],
    ) -> [f32; 2] {
        // COMISS / JBE 在无序时也选 w。
        let span = if h > w { h } else { w };
        let rx = w / span;
        let ry = h / span;
        self.m654[6..8].copy_from_slice(&translation);
        self.m69c[0] = rx * vw;
        self.m69c[4] = ry * vh;
        self.m69c[6] = ((1.0 - rx) * 0.5) * vw;
        self.m69c[7] = ((1.0 - ry) * 0.5) * vh;
        self.m6e4[0] = w;
        self.m6e4[1] = 0.0;
        self.m6e4[3] = 0.0;
        self.m6e4[4] = h;
        self.m6e4[6..8].copy_from_slice(&origin);
        [rx, ry]
    }
}

/// FUN_6f39a680 前两次乘法。点击路径无需其余三个输出槽。
pub fn click_matrix(m678: &Mat3, m6c0: &Mat3, m6e4: &Mat3) -> Mat3 {
    mat_mul(m6e4, &mat_mul(m6c0, m678))
}

/// 合成段（K6 乘序）：按 [`MUL_CHAIN`] 五步乘链产四积（+0x72c／+0x750／+0x774／
/// +0x798）。**只有乘序式与操作数链钉值——不造执行台预期值**。
pub fn composite(inp: &CompositeInput) -> [(Slot, Mat3); 4] {
    let m72c = click_matrix(inp.m678, inp.m6c0, inp.m6e4);
    let m750 = mat_mul(inp.m69c, inp.m708);
    let m774 = mat_mul(inp.m654, &m750);
    let m798 = mat_mul(inp.s, inp.m708);
    [
        (Slot::M72c, m72c),
        (Slot::M750, m750),
        (Slot::M774, m774),
        (Slot::M798, m798),
    ]
}

/// 点击事件消费面（`[evt+0x10]` 按钮、`[evt+0x14]`/`[evt+0x18]` 世界坐标）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClickEvent {
    /// `[evt+0x10]`。
    pub button: u32,
    /// `[evt+0x14]`。
    pub wx: f32,
    /// `[evt+0x18]`。
    pub wy: f32,
}

/// 点击体调用记录面。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ClickOp {
    /// 世界点选取 `FUN_6f3a76d0(this, &{wx,wy,0})`。
    Pick(u32, [f32; 3]),
    /// 当前相机取用 `FUN_6f398520(this)`（→cam）。
    CurrentCamera(u32),
    /// UI 刷新 `FUN_6f356e50(cam)`。
    Refresh(u32),
}

/// 点击体 `FUN_6f3a4aa0(this, evt)`：左键门（`[evt+0x10]==1`）⇒ 世界点选取；
/// 恒跑刷新链（`FUN_6f398520`→`FUN_6f356e50`）。`cam`＝`FUN_6f398520` 回值
/// （替身输入面）。
pub fn click_body(this: u32, evt: &ClickEvent, cam: u32, ops: &mut Vec<ClickOp>) {
    if evt.button == 1 {
        ops.push(ClickOp::Pick(this, [evt.wx, evt.wy, 0.0]));
    }
    ops.push(ClickOp::CurrentCamera(this));
    ops.push(ClickOp::Refresh(cam));
}

/// 相机移动体调用记录面。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CamMoveOp {
    /// 当前相机取用 `FUN_6f398520(this)`（→cam）。
    CurrentCamera(u32),
    /// `PanCameraTo(cam, wx, wy)`。
    PanCamera(u32, f32, f32),
    /// 尾跳 `FUN_6f3a54f0(evt)`。
    TailJump(u32),
}

/// 相机移动事件消费面（`[evt+8]` 码＋两坐标）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CamMoveEvent {
    /// `[evt+8]`。
    pub code: u32,
    /// `[evt+0x14]`。
    pub wx: f32,
    /// `[evt+0x18]`。
    pub wy: f32,
}

/// 相机移动体 `FUN_6f3a0250(this, evt)`：`evt+8==0x10065` ⇒
/// `FUN_6f398520(this)`→PanCameraTo(cam,[evt+0x14],[evt+0x18]) 返 1；
/// `==0x50064` ⇒ 尾跳返 1；否则返 0 无调用。
pub fn camera_move(this: u32, evt: &CamMoveEvent, cam: u32, ops: &mut Vec<CamMoveOp>) -> i32 {
    if evt.code == EVT_CODE_PAN {
        ops.push(CamMoveOp::CurrentCamera(this));
        ops.push(CamMoveOp::PanCamera(cam, evt.wx, evt.wy));
        1
    } else if evt.code == EVT_CODE_TAIL {
        ops.push(CamMoveOp::TailJump(evt_id(evt)));
        1
    } else {
        0
    }
}

fn evt_id(evt: &CamMoveEvent) -> u32 {
    // 尾跳实参＝事件对象本体；模型以码字段代对象标识（调用形记录面）。
    evt.code
}
