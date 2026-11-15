//! CGxDevice 接口形状 + 双后端形状层（render 设备层）。
//!
//! 消费证据（零桥写码刀，全部在库）：
//! - **E-0106 §⑪**（已落码 [`crate::devchain`]，只读消费）：CGxDevice 基表
//!   `0x6f95d738` 45 槽（三锚 槽3=总装前置 `FUN_6f0e4f10`/槽7=gamma 存值器
//!   `FUN_6f0e50a0`/槽17=帧调度 `FUN_6f0e65a0`）+ OGL 派生表 `0x6f95d960` 45 槽
//!   全量（[`devchain::OGL_VTABLE_SLOTS`]）+ COL/TD/表尾内嵌串。
//! - **E-0142**：双后端定案——CGxDeviceD3d（默认）/CGxDeviceOpenGL（选配），
//!   后端选择器（默认 D3D；"Gfx OpenGL"≠0 或 `-opengl` 才切 GL；`-d3d` 回置）。
//! - **E-0174**：CGxDeviceD3d vtable=`0x6f95d87c` 三表（基/GL/D3D）45 槽对照
//!   （共享 12/相异 33；基表占位桩 {1,9,12,13,14,44}；GL 沿用基表 {39,40,41}）。
//! - **E-0011**：GL 导入面=语义清单锚（OPENGL32.dll 静态导入 50 函数：wgl 上下文
//!   族/固定管线状态族/顶点数组路径/读回面）——GL 后端的调用词汇表以此为界。
//!
//! 建模口径（RENDER.md「自有固定管线状态层 + 可替换后端」映射）：
//! - 本模块只做**接口形状与槽位映射**：trait 方法面=已锚槽语义；未锚槽语义
//!   （实参/返回/函数体未取证）只落槽位表与形状级标记，**不预设行为**。
//! - GL 后端=活路径优先：wgpu 不表达的固定管线语义按**状态层等价重建**
//!   （命令记录 [`gl::GlCall`] 为状态层等价物，非 wgpu 映射声明）。
//! - D3D 后端=收口面就绪：槽映射表+形状（E-0174 三表对照），**不实现 D3D9
//!   本体**（E-0142 适用范围明记「D3D9 后端实跑未证」）。
//! - 槽位分类/表值全部可对活档字节复核（测试 `render_device_e0106`）。

pub mod d3d_shape;
pub mod gamma;
pub mod gl;
pub mod initial_state;

use crate::devchain::{self, BackendKind};

pub use d3d_shape::{CGxDeviceD3d, D3dEvent};
pub use gamma::{
    apply_gamma_model, device_active_reverse_query, gamma_thunk_apply, gray_ramp, perturbed_exp,
    ramp_level, wm_setfocus_reapply_allowed, GammaRand, GammaReapplySite, GrayRamp,
};
pub use gl::{CGxDeviceOpenGL, GlCall, SlotEvent};
pub use initial_state::{
    ambient_color_params, light_color_params, light_position, DeviceInitState, FlushSite,
    InitLightSource, PresentStates,
};

// ---------------------------------------------------------------------------
// 槽位锚（E-0106 §⑪ + E-0142/E-0174 槽语义；只列有证据锚的槽）
// ---------------------------------------------------------------------------

/// 槽0（vt+0x00）：纹理上传。GL=`devchain::FN_GL_TEX_UPLOAD`（E-0046/E-0112
/// 唯一入口，edge_clamp 读点 0x6f0eb6ba 在体内）；D3D=0x6f0f02b0（E-0174 表）。
pub const SLOT_TEX_UPLOAD: usize = 0;
/// 槽1（vt+0x04）：渲染状态 apply。GL=`devchain::STATE_APPLY`（E-0106 §⑨
/// 槽1 switch 五态）；基表=占位桩 0x6f771134；D3D=0x6f0ef170。
pub const SLOT_RENDER_STATE_APPLY: usize = 1;
/// 槽3（vt+0x0c）：设备总装。GL=`devchain::FN_ASSEMBLE_BODY`（E-0022 单一数据
/// 引用 0x6f95d96c 定案）；D3D=0x6f0ebf70（E-0174 callers 空=虚调定案）；
/// 基表锚=`devchain::CGX_BASE_SLOT3_ASSEMBLE_PRE`（E-0018 总装前置）。
pub const SLOT_ASSEMBLE: usize = 3;
/// 槽5（vt+0x14）：模式重切换。GL=`devchain::FN_MODE_RETRY`（0x6f0e7670，
/// "Unable to set graphics mode" 两轮重试）；D3D=0x6f0ec050（模式重应用，
/// E-0174 GL 槽5 对偶）；基表=0x6f0e5050（= `devchain::FN_MODE_COPY_TO_DEV`）。
pub const SLOT_MODE_RESWITCH: usize = 5;
/// 槽7（vt+0x1c）：gamma。基表=存值器（`devchain::GAMMA_SETTER`，存
/// this+0xd8）；派生覆写=应用体（GL=`devchain::GAMMA_APPLY_BODY` 0x6f0e7750 /
/// D3D=`devchain::GAMMA_SECOND_BODY` 0x6f0ec0d0——双后端同槽分工，E-0175 E3）。
/// 公开入口=`devchain::GAMMA_PUBLIC_THUNK`（单例 vt+0x1c 直达派生槽7）。
pub const SLOT_GAMMA: usize = 7;
/// 槽15（vt+0x3c）：清屏色落点。三表同址 0x6f0e66f0（E-0174 三表同值）；
/// callers（`devchain::FN_CLEAR_RELAY` 0x6f0e3790 单参转发）均传
/// `devchain::CLEAR_COLOR` 0xff000000（E-0142 事实C）。体语义未开。
pub const SLOT_CLEAR: usize = 15;
/// 槽17（vt+0x44）：帧调度（基=`devchain::CGX_BASE_SLOT17_FRAME_SCHED`
/// FUN_6f0e65a0，E-0018 消费槽）vs 帧呈现（GL=0x6f0f0cc0 wglSwapLayerBuffers/
/// D3D=0x6f0ed080）——基类调度/派生呈现分工（E-0106 §⑪）。
pub const SLOT_FRAME: usize = 17;

/// 槽内偏移：`vt + slot*4`（0x18B 虚表槽步进）。
pub fn slot_offset(slot: usize) -> u32 {
    (slot * 4) as u32
}

// ---------------------------------------------------------------------------
// 三表 45 槽（E-0174 摘要「D3 CGxDeviceD3d vtable 45 槽对照」机械转录；
// GL 列不重复落码——消费 devchain::OGL_VTABLE_SLOTS；活档复核见测试）
// ---------------------------------------------------------------------------

/// CGxDevice 基表 45 槽（base 列；E-0174 摘要对照表转录；占位桩=0x6f771134）。
pub const BASE_VTABLE_SLOTS: [u32; 45] = [
    0x6f0e_5580, // 0
    0x6f77_1134, // 1  占位桩
    0x6f0e_4ba0, // 2
    0x6f0e_4f10, // 3  总装前置（E-0106 基表锚）
    0x6f0e_4f60, // 4
    0x6f0e_5050, // 5  =devchain::FN_MODE_COPY_TO_DEV（E-0174 对照注）
    0x6f0e_5040, // 6
    0x6f0e_50a0, // 7  gamma 存值器（=devchain::GAMMA_SETTER，E-0106 基表锚）
    0x6f0e_50c0, // 8
    0x6f77_1134, // 9  占位桩
    0x6f0e_50d0, // 10
    0x6f0e_5010, // 11
    0x6f77_1134, // 12 占位桩
    0x6f77_1134, // 13 占位桩
    0x6f77_1134, // 14 占位桩
    0x6f0e_66f0, // 15 清屏色落点（三表同值）
    0x6f0e_6570, // 16
    0x6f0e_65a0, // 17 帧调度（E-0106 基表锚）
    0x6f0e_71d0, // 18
    0x6f0e_7100, // 19
    0x6f0e_71a0, // 20
    0x6f0e_7230, // 21
    0x6f0e_70e0, // 22
    0x6f0e_7140, // 23
    0x6f0e_7050, // 24
    0x6f0e_7030, // 25
    0x6f0e_5bc0, // 26
    0x6f0e_5bd0, // 27
    0x6f0e_5ba0, // 28
    0x6f0e_5c30, // 29
    0x6f0e_5c50, // 30
    0x6f0e_5bf0, // 31
    0x6f0e_5c40, // 32
    0x6f0e_5690, // 33
    0x6f0e_5660, // 34
    0x6f0e_5760, // 35
    0x6f0e_5140, // 36
    0x6f0e_57e0, // 37
    0x6f0e_5840, // 38
    0x6f0e_5970, // 39
    0x6f0e_5990, // 40
    0x6f0e_5980, // 41
    0x6f0e_6980, // 42
    0x6f0e_6ab0, // 43
    0x6f77_1134, // 44 占位桩
];

/// 基表占位桩槽（0x6f771134=CRT 带 0x6f771125 栈 cookie 邻域公共桩；纯虚占位
/// 嫌疑**未证**——E-0174 原话沿留）。
pub const BASE_PLACEHOLDER_VA: u32 = 0x6f77_1134;
pub const BASE_PLACEHOLDER_SLOTS: [usize; 6] = [1, 9, 12, 13, 14, 44];

/// 三表同值槽（基类默认未覆写；D3D==GL==base）——E-0174「共享 12/45」。
pub const SHARED_SLOTS: [usize; 12] = [10, 11, 15, 22, 24, 25, 33, 34, 35, 36, 37, 38];

/// GL 沿用基表而 D3D 特化的槽（GL==base 且 D3D≠base）——E-0174 对照列。
pub const GL_INHERIT_BASE_SLOTS: [usize; 3] = [39, 40, 41];

/// 槽位分类（E-0174 三表对照定性）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotClass {
    /// 三表同值——基类默认未覆写。
    SharedDefault,
    /// GL 沿用基表、D3D 特化。
    GlInheritsBase,
    /// 双后端各自特化（D3D≠GL；含基表为占位桩而被双后端覆写的槽）。
    DerivedSpecialized,
}

/// 逐槽分类（E-0174 对照表；其余槽=相异槽 33/45 的余集）。
pub fn slot_class(slot: usize) -> SlotClass {
    if SHARED_SLOTS.contains(&slot) {
        SlotClass::SharedDefault
    } else if GL_INHERIT_BASE_SLOTS.contains(&slot) {
        SlotClass::GlInheritsBase
    } else {
        SlotClass::DerivedSpecialized
    }
}

// ---------------------------------------------------------------------------
// 提交带原语包装族（E-0234 g..j 事实A 消费——2026-11-15 提交带消费刀；
// 探针 probe_e0234_submitband.py 36/36 双跑同哈希 54b9afe7…）
// ---------------------------------------------------------------------------

/// 槽26（vt+0x68）：提交区间进——包装 `FUN_6f0e35b0`（`[0x6fbc543c]++`＋当前
/// 设备（`DAT_6fbc5420`）虚槽 26 尾跳；阴影提交端 6f0dc380 首调）。设备侧
/// 实现体（基 0x6f0e5bc0/GL 0x6f0f17a0/D3D 0x6f0eea50）**未逐**——槽语义=
/// 包装调用面证据级。
pub const SLOT_SUBMIT_BAND_BEGIN: usize = 26;
/// 槽27（vt+0x6c）：纹理提交进——包装 `FUN_6f0e3550`（`[0x6fbc5440]++`＋尾跳
/// 槽 27；参数=纹理柄，`FUN_6f0e3520(param)` 三连之首）。
pub const SLOT_TEX_SUBMIT_BEGIN: usize = 27;
/// 槽28（vt+0x70）：纹理提交核心——包装 `FUN_6f0e3540`（纯尾跳无计数；三连
/// 中位）。
pub const SLOT_TEX_SUBMIT_CORE: usize = 28;
/// 槽29（vt+0x74）：纹理提交出——包装 `FUN_6f0e3640`（`[0x6fbc5440]--`＋尾跳
/// 槽 29；三连尾位）。
pub const SLOT_TEX_SUBMIT_END: usize = 29;
/// 槽30（vt+0x78）：提交区间出——包装 `FUN_6f0e3670`（asm 定谳：`MOV ECX,
/// [0x6fbc5420]; DEC [0x6fbc543c]; MOV EAX,[ECX]; JMP [EAX+0x78]`——尾跳非
/// call）。
pub const SLOT_SUBMIT_BAND_END: usize = 30;
/// 槽38（vt+0x98）：绑定辅助——包装 `FUN_6f0e34b0`（纯尾跳；阴影提交端
/// `DAT_6fbc53c4`+绑定对之一）。三表同值 0x6f0e5840（[`SHARED_SLOTS`] 成员）。
pub const SLOT_TEX_BIND_AUX: usize = 38;

/// 提交带包装体行（E-0234 g..j 事实A：薄包装=「全局计数器配对 ++/−−＋当前
/// 设备虚槽尾跳」形；双计数器 543c（区间对 35b0/3670）/5440（纹理提交对
/// 3550/3640）=提交嵌套深度）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubmitBandWrapper {
    /// 包装体 VA。
    pub va: u32,
    /// 目标设备虚槽。
    pub slot: usize,
    /// 计数器写（`(地址, ±1)`；None=纯尾跳无计数）。
    pub counter: Option<(u32, i32)>,
}

/// 提交带包装族六行（E-0234 g/j raw 逐体；6f0e3520=纹理提交三连编排
/// {3550→3540→3640}，非独立包装不入表）。
pub const SUBMIT_BAND_WRAPPERS_E0234: [SubmitBandWrapper; 6] = [
    SubmitBandWrapper {
        va: 0x6f0e_35b0,
        slot: SLOT_SUBMIT_BAND_BEGIN,
        counter: Some((0x6fbc_543c, 1)),
    },
    SubmitBandWrapper {
        va: 0x6f0e_3670,
        slot: SLOT_SUBMIT_BAND_END,
        counter: Some((0x6fbc_543c, -1)),
    },
    SubmitBandWrapper {
        va: 0x6f0e_3550,
        slot: SLOT_TEX_SUBMIT_BEGIN,
        counter: Some((0x6fbc_5440, 1)),
    },
    SubmitBandWrapper {
        va: 0x6f0e_3640,
        slot: SLOT_TEX_SUBMIT_END,
        counter: Some((0x6fbc_5440, -1)),
    },
    SubmitBandWrapper {
        va: 0x6f0e_3540,
        slot: SLOT_TEX_SUBMIT_CORE,
        counter: None,
    },
    SubmitBandWrapper {
        va: 0x6f0e_34b0,
        slot: SLOT_TEX_BIND_AUX,
        counter: None,
    },
];

/// 包装体 VA → 行查询（E-0234 g..j 消费面：调用站按 VA 归型）。
pub fn submit_band_wrapper(va: u32) -> Option<SubmitBandWrapper> {
    SUBMIT_BAND_WRAPPERS_E0234
        .iter()
        .copied()
        .find(|w| w.va == va)
}

/// 纹理提交三连编排体（`FUN_6f0e3520(param)`：3550(param)→3540→3640——
/// E-0234 g raw；独立常量供调用站对合）。
pub const TEX_SUBMIT_RELAY_E0234: u32 = 0x6f0e_3520;

/// 渲染态八连体（`FUN_6f0e1380`=8×`FUN_6f0e11d0`；单元=条件门
/// `[ECX+8]≠0 ∧ [ECX]≠0`→`FUN_6f0e38a0(0,0x100,0x100)`——E-0234 j raw；
/// ECX 对象域未定性=沿留）。
pub const RENDER_STATE_OCTET_E0234: u32 = 0x6f0e_1380;
pub const RENDER_STATE_UNIT_E0234: u32 = 0x6f0e_11d0;

// ---------------------------------------------------------------------------
// 后端选择器契约（E-0142 事实B 形状级；纯函数体=devchain 同源转发）
// ---------------------------------------------------------------------------

/// 后端选择（E-0142 选择器面形状级转发）：默认 D3D；`-opengl`（开关号 1，
/// [`devchain::SW_OPENGL`]）或注册表 "Gfx OpenGL"≠0 → GL；`-d3d`（开关号 0）→
/// 强制回 D3D。语义体= [`devchain::backend_select`]（零复制，单一事实源）。
pub fn select_backend(sw_opengl: bool, sw_d3d: bool, reg_gfx_opengl: u32) -> BackendKind {
    devchain::backend_select(sw_opengl, sw_d3d, reg_gfx_opengl)
}

/// 后端工厂身份（E-0142 事实A/E-0139）：GL=`devchain::FN_GL_FACTORY`
/// （Ordinal_401(0xbfc,…,9)）；D3D=`devchain::FN_D3D_FACTORY`
/// （Ordinal_401(0x1ef8,…,0x5c)）。
pub fn backend_factory(kind: BackendKind) -> u32 {
    match kind {
        BackendKind::OpenGL => devchain::FN_GL_FACTORY,
        BackendKind::D3d => devchain::FN_D3D_FACTORY,
    }
}

/// 后端对象大小（E-0142 断言串分配器实参）：GL=0xbfc / D3D=0x1ef8（字节）。
pub fn backend_obj_size(kind: BackendKind) -> usize {
    match kind {
        BackendKind::OpenGL => devchain::GL_OBJ_SIZE,
        BackendKind::D3d => devchain::D3D_OBJ_SIZE,
    }
}

/// 后端派生表 VA：GL=`devchain::GL_VTABLE_VA`（0x6f95d960）；
/// D3D=`d3d_shape::D3D_VTABLE_VA`（0x6f95d87c，E-0174 ctor imm32+COL 双源）。
pub fn backend_vtable_va(kind: BackendKind) -> u32 {
    match kind {
        BackendKind::OpenGL => devchain::GL_VTABLE_VA,
        BackendKind::D3d => d3d_shape::D3D_VTABLE_VA,
    }
}

// ---------------------------------------------------------------------------
// CGxDevice trait 形状（槽语义→方法面；只展开有证据锚的槽位）
// ---------------------------------------------------------------------------

/// CGxDevice 接口形状（基表 `devchain::CGX_BASE_VTABLE_VA` 0x6f95d738 45 槽）。
///
/// 方法面只映射**有证据锚的槽语义**；45 槽中未锚槽（E-0106 未决「基表 45 槽
/// 逐槽语义」沿留）不入 trait——其表值仍在 [`BASE_VTABLE_SLOTS`]/
/// [`devchain::OGL_VTABLE_SLOTS`]/[`d3d_shape::D3D_VTABLE_SLOTS`] 三表全量。
/// 占位参数的方法（`tex_upload`/`assemble`/`mode_reswitch`/`frame`）为**形状级
/// 占位**：槽语义已锚（表值/调用面），实参与返回形状未取证，后续取证窗闭合后
/// 扩签名——本 trait 不冒充任何未证行为。
pub trait CGxDevice {
    /// 后端身份（E-0142 双实现）。
    fn kind(&self) -> BackendKind;

    /// 槽0（vt+0x00）纹理上传。GL 活路径= [`devchain::FN_GL_TEX_UPLOAD`] 语义域
    /// （E-0046 wrap/0x812f 扩展感知面在 `render::texture` 已产品化）；实参形状
    /// 未取证——形状级占位。
    fn tex_upload(&mut self);

    /// 槽1（vt+0x04）渲染状态 apply：`switch(idx)` 五态（E-0106 §⑨ 定案；
    /// 映射= [`devchain::render_state_op`]，值源=A 栈 this+0x52c+idx*0x14）。
    /// GL/D3D 各自覆写（基表此槽=占位桩）。
    fn render_state_apply(&mut self, idx: u32);

    /// 槽3（vt+0x0c）设备总装（GL 总装体 0x6f0e74e0：GetDC→wglMakeCurrent→
    /// 扩展探测→GL 初始态 E-0012/E-0018；D3D 总装体 0x6f0ebf70）。实参形状
    /// 未取证——形状级占位。
    fn assemble(&mut self);

    /// 槽5（vt+0x14）模式重切换（GL=`devchain::FN_MODE_RETRY` 语义域；D3D=
    /// 0x6f0ec050 模式重应用）。实参形状未取证——形状级占位。
    fn mode_reswitch(&mut self);

    /// 槽7（vt+0x1c）gamma：调用面=公开 thunk [`devchain::GAMMA_PUBLIC_THUNK`]
    /// `(*单例→vt+0x1c)(gamma_f, force)`（E-0106 §⑩）。基表默认=存值器（仅存
    /// this+0xd8）；派生覆写=激活门+epsilon 门+ramp 应用（GL/D3D，语义落
    /// `gamma` 模块——E-0106 §⑩/E-0175 五项消费）。
    fn gamma_apply(&mut self, gamma_f: f32, force: bool);

    /// 槽15（vt+0x3c）清屏色落点：单参（`devchain::CLEAR_SLOT`/`CLEAR_SLOT_OFF`
    /// 转发面），callers 均传 0xff000000。体语义未开——实参面为证。
    fn clear(&mut self, color: u32);

    /// 槽17（vt+0x44）帧调度/呈现（基类调度 `FUN_6f0e65a0`：帧计数/时间源/
    /// ≤4 场景 pass 虚调，E-0018；GL 派生=帧呈现 wglSwapLayerBuffers+截图分支，
    /// E-0174 D1）。实参形状未取证——形状级占位。
    fn frame(&mut self);
}

// ---------------------------------------------------------------------------
// 提交带实现面（E-0234 k..l 消费——2026-11-15 绘制站刀；探针
// probe_e0234_submitimpl.py 25/25 双跑同哈希 9ac0cab1…）
// ---------------------------------------------------------------------------

/// 引擎图元型域（k..l 事实4：GL 枚举表 `DAT_6fb66d8c` 值域=枚举本体；
/// 型 6 越界=垫 0 不入域）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrimKind {
    /// 型 0→GL_POINTS(0)。
    Points = 0,
    /// 型 1→GL_LINES(1)。
    Lines = 1,
    /// 型 2→GL_LINE_STRIP(3)。
    LineStrip = 2,
    /// 型 3→GL_TRIANGLES(4)。
    Triangles = 3,
    /// 型 4→GL_TRIANGLE_STRIP(5)。
    TriangleStrip = 4,
    /// 型 5→GL_TRIANGLE_FAN(6)。
    TriangleFan = 5,
}

/// 每图元顶点数表（`DAT_6fb665e8` 前六项零桥钉值 {1,2,1,3,1,1}——
/// k..l 事实4；索引=[`PrimKind`] 判别值）。
pub const PRIM_VERTS_PER_E0234: [u32; 6] = [1, 2, 1, 3, 1, 1];
/// 退化修正减表（`DAT_6fb66600` 前六项 {0,0,1,0,2,2}——LINE_STRIP−1/
/// TRI_STRIP·FAN−2 标准图元计数代数）。
pub const PRIM_DEGENERATE_SUB_E0234: [i32; 6] = [0, 0, 1, 0, 2, 2];
/// 引擎型→GL 枚举表（`DAT_6fb66d8c` 前七项 {0,1,3,4,5,6,0}；末位=型 6
/// 越界垫，不入 [`PrimKind`] 域）。
pub const PRIM_GL_MODE_E0234: [u32; 6] = [0, 1, 3, 4, 5, 6];

/// 图元计数公式（k..l 事实4：`FUN_6f0e5b70` 转录——`DIV≠1 才除`，后减退化
/// 修正；`count`=索引/顶点数、`kind`=图元型）。
pub fn prim_count_e0234(count: u32, kind: PrimKind) -> i32 {
    let k = kind as usize;
    let div = PRIM_VERTS_PER_E0234[k];
    let n = if div != 1 { count / div } else { count };
    n as i32 - PRIM_DEGENERATE_SUB_E0234[k]
}

/// 基类统计累加器域（k..l 事实1：槽 26/27/28 基表体的可执行子集）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SubmitBandStats {
    /// `[this+0x5c]` 绘制调用累计（槽 26 基体 `+=param`）。
    pub draw_acc_05c: i32,
    /// `[this+0x60]` 图元数累计（槽 28 基体 `+=prim_count(暂存)`）。
    pub prims_acc_060: i32,
    /// `[this+0x64]` 调用计数（槽 28 基体 `+=1`）。
    pub calls_064: i32,
    /// `[this+0x74]` 图元型暂存（槽 27 基体）。
    pub kind_staged_074: u32,
    /// `[this+0x78]` 数量暂存（槽 27 基体）。
    pub count_staged_078: u32,
}

impl SubmitBandStats {
    /// 槽 26 基体（`5bc0(param)`：绘制累计 +=param）。
    pub fn band_begin_05c(&mut self, param: i32) {
        self.draw_acc_05c += param;
    }
    /// 槽 27 基体（`5bd0(kind,count)`：暂存对）。
    pub fn tex_submit_stage_074_078(&mut self, kind: u32, count: u32) {
        self.kind_staged_074 = kind;
        self.count_staged_078 = count;
    }
    /// 槽 28 基体（`5ba0`：图元累计 +=prim_count(暂存) + 调用计数++；
    /// 暂存型越界（≥6）=不猜，返 None 不累加）。
    pub fn tex_submit_core_060_064(&mut self) -> Option<i32> {
        let kind = PrimKind::try_from(self.kind_staged_074).ok()?;
        let p = prim_count_e0234(self.count_staged_078, kind);
        self.prims_acc_060 += p;
        self.calls_064 += 1;
        Some(p)
    }
}

impl TryFrom<u32> for PrimKind {
    type Error = ();
    fn try_from(v: u32) -> Result<Self, Self::Error> {
        Ok(match v {
            0 => PrimKind::Points,
            1 => PrimKind::Lines,
            2 => PrimKind::LineStrip,
            3 => PrimKind::Triangles,
            4 => PrimKind::TriangleStrip,
            5 => PrimKind::TriangleFan,
            _ => return Err(()),
        })
    }
}

/// GL 绘制站形状（k..l 事实2：槽 28 `FUN_6f0f1750` 的重建侧等价形——
/// 暂存三元组消费点+调用序）。GL 端逐参=glDrawElements 实参直转录。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlDrawCallE0234 {
    /// `mode=DAT_6fb66d8c[[this+0xbc0]]`（引擎型→GL 枚举）。
    pub mode: u32,
    /// `count=[this+0xbc4]`（索引数）。
    pub count: u32,
    /// `type=0x1403`（GL_UNSIGNED_SHORT——恒定字面量）。
    pub index_type: u32,
    /// `indices=[this+0xbc8]`（模型输入；设备内存域）。
    pub indices: u32,
    /// `[this+0x504]&0x20==0 → glFinish()` 门读数（false=门开调 glFinish）。
    pub finish_gate_open: bool,
}

/// GL 索引类型字面量（`0x1403`=GL_UNSIGNED_SHORT，k..l 事实2 直转录）。
pub const GL_UNSIGNED_SHORT_E0234: u32 = 0x1403;

/// GL 绘制站决策（槽 27 暂存镜像+槽 28 发射；`flag_504_20`=`[this+0x504]&0x20`
/// 读数）。型越界=不猜（None——发射域外位形不冒充）。
pub fn gl_draw_elements_e0234(
    kind: u32,
    count: u32,
    indices: u32,
    flag_504_20: bool,
) -> Option<GlDrawCallE0234> {
    let k = PrimKind::try_from(kind).ok()?;
    Some(GlDrawCallE0234 {
        mode: PRIM_GL_MODE_E0234[k as usize],
        count,
        index_type: GL_UNSIGNED_SHORT_E0234,
        indices,
        finish_gate_open: !flag_504_20,
    })
}

/// D3D 绘制站形状（k..l 事实3：槽 28 `FUN_6f0ee9f0`——设备指针
/// `[this+0x584]`（**E-0226「ec400 创建写站 ppDev=&this+0x584」字段对合**）
/// 的 IDirect3DDevice9 vt+0x148=DrawIndexedPrimitive 虚调+基暂存镜像
/// `+0x714/+0x718`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct D3DDrawCallE0234 {
    /// 设备对象指针（[this+0x584]）。
    pub device_584: u32,
    /// 虚表偏移（恒 0x148=IDirect3DDevice9::DrawIndexedPrimitive 槽）。
    pub vt_off: u32,
    /// 图元型镜像（[this+0x714]←[+0x74]）。
    pub kind_mirror_714: u32,
    /// 数量镜像（[this+0x718]←[+0x78]）。
    pub count_mirror_718: u32,
}

/// D3D 绘制站决策（模型输入=device/暂存镜像；虚调形状不产副作用）。
pub fn d3d_draw_indexed_primitive_e0234(
    device_584: u32,
    kind_staged: u32,
    count_staged: u32,
) -> D3DDrawCallE0234 {
    D3DDrawCallE0234 {
        device_584,
        vt_off: 0x148,
        kind_mirror_714: kind_staged,
        count_mirror_718: count_staged,
    }
}

/// predraw 链形状（k..l 事实5：双后端五连同构，尾步共享 `6f0e54f0`）。
pub struct PredrawChainE0234;
impl PredrawChainE0234 {
    /// GL 链（`6f0eaa30`）：五体 VA。
    pub const GL: [u32; 5] = [
        0x6f0e_ad80,
        0x6f0e_ac20,
        0x6f0e_aa60,
        0x6f0e_b230,
        0x6f0e_54f0,
    ];
    /// D3D 链（`6f0ef910`）：五体 VA。
    pub const D3D: [u32; 5] = [
        0x6f0e_fb60,
        0x6f0e_fac0,
        0x6f0e_f940,
        0x6f0e_fe30,
        0x6f0e_54f0,
    ];
}
