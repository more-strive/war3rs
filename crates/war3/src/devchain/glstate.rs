//! GL 能力面与渲染状态簇（§⑨⑩：扩展四 needle/纹理单元钳制/D3D format 表读/GL 状态脏队列模型+CGxDevice 基表槽读）。
use super::*;

/// GL 扩展名→能力面归类（四 needle 白名单；其余扩展不参与原版分支）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlExtensionEffect {
    /// GL_EXT_compiled_vertex_array：LockArrays 指针对＋批绘尾条件锁。
    CompiledVertexArrays,
    /// GL_ARB_multitexture：纹理单元上限＋34 ARB 指针（缺失→单元降 1）。
    Multitexture,
    /// GL_EXT_bgra：存而零读（静态无消费方）。
    BgraStoredUnread,
    /// GL_EXT_texture_edge_clamp：纹理上传 wrap 分支能力位（0x812f 真身）。
    TextureEdgeClamp,
}

/// 四 needle 归类（非白名单扩展→`None`=原版不分支）。
pub fn gl_extension_effect(name: &str) -> Option<GlExtensionEffect> {
    match name {
        "GL_EXT_compiled_vertex_array" => Some(GlExtensionEffect::CompiledVertexArrays),
        "GL_ARB_multitexture" => Some(GlExtensionEffect::Multitexture),
        "GL_EXT_bgra" => Some(GlExtensionEffect::BgraStoredUnread),
        "GL_EXT_texture_edge_clamp" => Some(GlExtensionEffect::TextureEdgeClamp),
        _ => None,
    }
}

/// 总装期纹理单元上限（`FUN_6f0e74e0` 取 `this[0x2b]=min(DAT_6fbc5e04,2)`，
/// E-0018 对合）。
pub fn texture_units_capped(units: u32) -> u32 {
    units.min(2)
}

// ---------------------------------------------------------------------------
// ⑦ 清屏色传入面（E-0142 事实C；E-0131 未决③ 的证据锚）
// ---------------------------------------------------------------------------

/// 清屏色转发体 `FUN_6f0e3790`（111B）：设备虚槽 15（`vt+0x3c`）单参转发。
pub const FN_CLEAR_RELAY: u32 = 0x6f0e_3790;
/// 清屏色转发虚槽号（15）与槽内偏移（0x3c）。
pub const CLEAR_SLOT: u32 = 15;
pub const CLEAR_SLOT_OFF: u32 = 0x3c;
/// 清屏色=0xff000000（不透明黑；callers=[`FN_ASSEMBLE`]/[`FN_RESTART`] 均传
/// 此值）。
pub const CLEAR_COLOR: u32 = 0xff00_0000;

// ---------------------------------------------------------------------------
// ⑧ 活档直读 API（测试/上层交叉锚用；Game.dll 1.27 基准）
// ---------------------------------------------------------------------------

/// D3D9 格式表活档读取（`DAT_6f95d930` 三 u32）。
pub fn read_d3d_format_table(image: &PeImage<'_>) -> Option<[u32; 3]> {
    let rva = image.va_to_rva(D3D_FORMAT_TABLE_VA)?;
    Some([
        image.read_u32(rva)?,
        image.read_u32(rva + 4)?,
        image.read_u32(rva + 8)?,
    ])
}

/// .rdata 串活档读取（按登记 VA 直读 C 串）。
pub fn read_str<'a>(image: &'a PeImage<'a>, va: u32, max: usize) -> Option<&'a str> {
    let rva = image.va_to_rva(va)?;
    image.cstr(rva, max)
}

// ---------------------------------------------------------------------------
// ⑨ 渲染状态脏队列（E-0106 事实①；E-0022 未决收口+两标签作废重挂）
// ---------------------------------------------------------------------------

/// 队列域走查体 `FUN_6f0e5270`：脏队列头四域布局见下列偏移。
pub const DIRTY_QUEUE_PROBE: u32 = 0x6f0e_5270;
/// 队列头 +0x24 = 容量。
pub const DIRTY_HEAD_CAPACITY: usize = 0x24;
/// 队列头 +0x28 = 计数（LIFO 出栈游标）。
pub const DIRTY_HEAD_COUNT: usize = 0x28;
/// 队列头 +0x2c = EGxRenderState 索引数组指针。
pub const DIRTY_HEAD_ARRAY: usize = 0x2c;
/// 队列头 +0x30 = 分配粒度。
pub const DIRTY_HEAD_GRANULARITY: usize = 0x30;
/// 队列扩容 `FUN_6f0e5f30`（Ordinal_405/401/403 三段）。
pub const DIRTY_GROW: u32 = 0x6f0e_5f30;
/// 容量向上取 2 幂 `FUN_6f0e4cc0`（登记例 5→8）。
pub const DIRTY_POW2_CEIL: u32 = 0x6f0e_4cc0;
/// 元素类型 RTTI 名串 VA（`.?AW4EGxRenderState@@`）。
pub const STATE_ENUM_NAME_VA: u32 = 0x6fb7_e3e8;
/// LIFO flush 体 `FUN_6f0e54f0`：计数递减出栈 idx；脏∧A≠B→虚调槽1
/// （`FUN_6f0ea310`）→ B←A → 清脏。
pub const DIRTY_FLUSH: u32 = 0x6f0e_54f0;
/// 槽1 体 `FUN_6f0ea310` = EF 渲染状态 apply（switch 五态，见
/// [`RenderStateOp`]）——OGL 派生表槽 1 同址。
pub const STATE_APPLY: u32 = 0x6f0e_a310;
/// A 栈（目标态）偏移 this+0x52c。
pub const A_STACK_OFF: usize = 0x52c;
/// A 栈槽步长 0x14（{d0@+0,d1@+4,d2@+8,?,脏标记@+0x10}）。
pub const A_SLOT_STRIDE: usize = 0x14;
/// A 栈槽内脏标记偏移。
pub const A_DIRTY_OFF: usize = 0x10;
/// A/B 栈槽数（EGxRenderState 五态）。
pub const STATE_SLOTS: usize = 5;
/// B 栈（影子）偏移 this+0x538（步长 0xc，{d0,d1,d2}）。
pub const B_STACK_OFF: usize = 0x538;
pub const B_SLOT_STRIDE: usize = 0xc;
/// flush 点四处：GL 初始态/场景刷新包装（ead80+ac20+aa60+eb230+54f0）/
/// 8 灯装配/`FUN_6f0ef910`。
pub const DIRTY_FLUSH_SITES: [u32; 4] = [0x6f0e_a500, 0x6f0e_aa30, 0x6f0e_f590, 0x6f0e_f910];

/// GL 常量（槽1 switch 内的立即数；语义名按标准 GL 头对照）。
pub const GL_POLYGON_OFFSET_FILL: u32 = 0x8037;
pub const GL_FRONT_AND_BACK: u32 = 0x0408;
pub const GL_AMBIENT_AND_DIFFUSE: u32 = 0x1602;
pub const GL_AMBIENT: u32 = 0x1600;
pub const GL_BLEND: u32 = 0x0ba1;
/// 槽1 态 0 的 polygonOffset 实参形状：`(f×−16.0, −1.0f)`。
pub const POLY_OFFSET_SLOPE_FACTOR: f32 = -16.0;
pub const POLY_OFFSET_UNITS: f32 = -1.0;

/// 槽1 switch 五态（E-0106 事实①；idx≥5 无登记）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RenderStateOp {
    /// 0：`glPolygonOffset(f×−16.0, −1.0f)`＋`GL_POLYGON_OFFSET_FILL` 开。
    PolygonOffset,
    /// 1：`glMaterialfv(GL_FRONT_AND_BACK, GL_AMBIENT_AND_DIFFUSE, RGBA u32×1/255)`。
    MaterialAmbientDiffuse,
    /// 2：同构 `GL_AMBIENT`。
    MaterialAmbient,
    /// 3：`GL_BLEND` 开关。
    BlendToggle,
    /// 4：空转。
    Noop,
}

/// 槽1 五态映射（越界 None——五态外无登记）。
pub fn render_state_op(idx: u32) -> Option<RenderStateOp> {
    match idx {
        0 => Some(RenderStateOp::PolygonOffset),
        1 => Some(RenderStateOp::MaterialAmbientDiffuse),
        2 => Some(RenderStateOp::MaterialAmbient),
        3 => Some(RenderStateOp::BlendToggle),
        4 => Some(RenderStateOp::Noop),
        _ => None,
    }
}

/// 容量向上取 2 幂（`FUN_6f0e4cc0`；登记例仅 5→8，其余输入不设断言）。
pub fn dirty_pow2_ceil(n: u32) -> u32 {
    n.next_power_of_two()
}

/// A 栈单槽投影（d0/d1/d2 + 脏标记）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StateSlot {
    pub d0: u32,
    pub d1: u32,
    pub d2: u32,
    pub dirty: bool,
}

/// B 栈影子初始化（`~A{d0,d1,d2}` 按位取反——**首刷必触发**：任何 A 值与
/// 其按位反必不相等）。
pub fn shadow_slots(a: &[StateSlot; STATE_SLOTS]) -> [[u32; 3]; STATE_SLOTS] {
    a.map(|s| [!s.d0, !s.d1, !s.d2])
}

/// LIFO flush 模型（`FUN_6f0e54f0`）：计数递减出栈 idx；槽脏 ∧ A≠B →
/// 虚调槽1（记录派发 idx）→ B←A → 清脏（出栈即清，无论是否派发）。
/// 返回派发序（LIFO=索引递减序）。
pub fn dirty_flush_lifo(
    a: &mut [StateSlot; STATE_SLOTS],
    b: &mut [[u32; 3]; STATE_SLOTS],
) -> Vec<u32> {
    let mut dispatched = Vec::new();
    for idx in (0..STATE_SLOTS).rev() {
        let slot = a[idx];
        let differs = b[idx] != [slot.d0, slot.d1, slot.d2];
        if slot.dirty && differs {
            dispatched.push(idx as u32);
            b[idx] = [slot.d0, slot.d1, slot.d2];
        }
        a[idx].dirty = false;
    }
    dispatched
}

// ---------------------------------------------------------------------------
// ⑩ gamma 换算链收尾（E-0106 事实②；E-0056/E-0018 时间源误标收口）
// ---------------------------------------------------------------------------

/// 引擎侧状态机分派器 `FUN_6f023310`（59 项跳表）。
pub const GAMMA_STATE_MACHINE: u32 = 0x6f02_3310;
/// 跳表基 `0x6f023844`（× `byte[0x6f0238bc]` 选择子，59 项全 .text）。
pub const GAMMA_JMP_TABLE: u32 = 0x6f02_3844;
pub const GAMMA_JMP_SELECTOR: u32 = 0x6f02_38bc;
pub const GAMMA_JMP_ENTRIES: usize = 59;
/// 状态 5 case VA（唯一调 gamma thunk 处；逐字节锚
/// `b8 64 00 00 00 …`，见测试）。
pub const GAMMA_CASE5_VA: u32 = 0x6f02_34af;
/// 状态 5 内 `call 0x6f0e3310` 站点（rel32=785958）。
pub const GAMMA_CASE5_CALL_VA: u32 = 0x6f02_34e5;
/// gamma 公开 thunk `FUN_6f0e3310`：`[DAT_6fbc5420→*→+0x1c](arg,0)`=
/// 派生槽 7。
pub const GAMMA_PUBLIC_THUNK: u32 = 0x6f0e_3310;
/// 派生槽 7 体 `FUN_6f0e7750`（epsilon 门＋ramp pow＋SetDeviceGammaRamp
/// `this+0x57c`；ramp 指数实参未决）。
pub const GAMMA_APPLY_BODY: u32 = 0x6f0e_7750;
/// gamma 缓存字段 `this+0xd8`：getter `FUN_6f0e5000`=`return *(float*)
/// (this+0xd8)`；存值器 [`GAMMA_SETTER`] 同字段（基表槽 7）。
pub const GAMMA_FIELD_OFF: usize = 0xd8;
pub const GAMMA_GETTER: u32 = 0x6f0e_5000;
pub const GAMMA_SETTER: u32 = 0x6f0e_50a0;
/// SetDeviceGammaRamp 缓冲字段 `this+0x57c`（对象化复核未决沿留）。
pub const GAMMA_RAMP_OFF: usize = 0x57c;
/// 第二应用体 `FUN_6f0ec0d0`：epsilon 门＋能力位 `this+0x594&0x20000`＋
/// `FUN_6f0e51f0()==0` 门 → 经 `this+0x584` 对象虚表槽 21（vt+0x54）落
/// ramp（非 USER32 直调）。
pub const GAMMA_SECOND_BODY: u32 = 0x6f0e_c0d0;
pub const GAMMA_SECOND_OBJ_OFF: usize = 0x584;
pub const GAMMA_SECOND_OBJ_VT_OFF: u32 = 0x54;
pub const GAMMA_CAP_FIELD_OFF: usize = 0x594;
pub const GAMMA_CAP_BIT: u32 = 0x2_0000;
pub const GAMMA_CAP_QUERY: u32 = 0x6f0e_51f0;
/// 运行期重应用四点（读 `FUN_6f0e5000` 缓存→再调槽 7）：WM_SETFOCUS（主窗
/// wndproc case 7 三守卫后）/模式切换/8 灯装配/BlizPlay TAB（强制 1.0f+
/// force=1）。
pub const GAMMA_REAPPLY_SITES: [u32; 4] = [0x6f0e_7e50, 0x6f0e_7670, 0x6f0e_f590, 0x6f0e_c940];
/// 换算式常量：除数 100.0f（位型 0x42c80000）/加数 0.0f/int→double 修正表
/// `{0.0, 2^32}`。
pub const GAMMA_DIVISOR_VA: u32 = 0x6f95_17b8;
pub const GAMMA_DIVISOR_BITS: u32 = 0x42c8_0000;
pub const GAMMA_ADD_VA: u32 = 0x6f95_17bc;
pub const GAMMA_INT_DOUBLE_FIX_VA: u32 = 0x6f95_17c0;

/// gamma 换算（状态 5 case 字节定案式）：`gamma_f=(100−arg)/100.0f`
/// （偏好原值域 0..100；默认 30→0.7）。与 `prefs` 应用分发的同源公式
/// （E-0106 同一证据面）交叉，不复制其分发语义。
pub fn gamma_convert(arg: i32) -> f32 {
    (100 - arg) as f32 / 100.0f32
}

// ---------------------------------------------------------------------------
// ⑪ CGxDevice 基表锚 + OGL 派生表全量（E-0106 事实③+col-vtable 机械 dump）
// ---------------------------------------------------------------------------

/// CGxDevice 基表 VA（45 槽；表头 -4 COL）。
pub const CGX_BASE_VTABLE_VA: u32 = 0x6f95_d738;
pub const CGX_BASE_SLOTS: usize = 45;
/// 基表 COL VA（signature 0/offset 0/td [`CGX_BASE_TD_VA`]）。
pub const CGX_BASE_COL_VA: u32 = 0x6fa7_081c;
/// 基表 TD VA（+8 名串 `.?AVCGxDevice@@`）。
pub const CGX_BASE_TD_VA: u32 = 0x6fb7_e454;
pub const CGX_BASE_TD_NAME: &str = ".?AVCGxDevice@@";
/// 基表槽 3 = `FUN_6f0e4f10`（E-0018 总装前置）。
pub const CGX_BASE_SLOT3_ASSEMBLE_PRE: u32 = 0x6f0e_4f10;
/// 基表槽 7 = [`GAMMA_SETTER`]（`FUN_6f0e50a0` gamma 存值——E-0056 第三
/// xref 0x6f95d754 落位；基表存值/派生槽 7 应用分工）。
///
/// 基表槽 17 = `FUN_6f0e65a0`（帧调度，E-0018 消费槽的接口定位）。
pub const CGX_BASE_SLOT17_FRAME_SCHED: u32 = 0x6f0e_65a0;
/// 基表表尾内嵌串（槽后非 COL）。
pub const CGX_BASE_TAIL_STRING: &str = "CGxDevice\\CGxDevice.cpp";

/// CGxDeviceOpenGl 派生表 VA（45 槽全量 dump；col-vtable 摘要机械提取）。
pub const OGL_COL_VA: u32 = 0x6fa7_08f8;
pub const OGL_TD_VA: u32 = 0x6fb7_e4a0;
pub const OGL_TD_NAME: &str = ".?AVCGxDeviceOpenGl@@";
/// OGL 表尾内嵌串 VA（表尾 0x6f95da14 起）。
pub const OGL_TAIL_STRING_VA: u32 = 0x6f95_da14;

/// OGL 派生表 45 槽（槽值=VA；锚位注记见 doc 注释，逐槽语义未决①）。
///
/// 锚位（与既有常量同址交叉）：槽0=[`FN_GL_TEX_UPLOAD`]、槽1=[`STATE_APPLY`]、
/// 槽3=[`FN_ASSEMBLE_BODY`]、槽5=[`FN_MODE_RETRY`]、槽7=[`GAMMA_APPLY_BODY`]、
/// 槽15=清屏色转发落点（[`CLEAR_SLOT`]）、槽17=`0x6f0f0cc0`（帧呈现循环，
/// wglSwapLayerBuffers——与基表槽17 帧调度 [`CGX_BASE_SLOT17_FRAME_SCHED`]
/// 分工：基类调度/派生呈现）。
pub const OGL_VTABLE_SLOTS: [u32; 45] = [
    0x6f0e_b600, // 0  GL 纹理上传唯一入口（E-0112/E-0046）
    0x6f0e_a310, // 1  EF 渲染状态 apply（槽1 switch 五态）
    0x6f0e_88d0, // 2
    0x6f0e_74e0, // 3  设备总装（=FN_ASSEMBLE_BODY）
    0x6f0e_7600, // 4
    0x6f0e_7670, // 5  模式重切换体（=FN_MODE_RETRY）
    0x6f0e_7650, // 6
    0x6f0e_7750, // 7  gamma 应用（派生覆写；基表槽7=存值器）
    0x6f0e_7880, // 8
    0x6f0e_78a0, // 9
    0x6f0e_50d0, // 10
    0x6f0e_5010, // 11
    0x6f0f_0a70, // 12
    0x6f0e_7440, // 13
    0x6f0f_0a30, // 14
    0x6f0e_66f0, // 15 清屏色转发落点（虚槽 15）
    0x6f0f_0bf0, // 16
    0x6f0f_0cc0, // 17 帧呈现循环（wglSwapLayerBuffers+截图分支）
    0x6f0f_11d0, // 18
    0x6f0f_1100, // 19
    0x6f0f_11b0, // 20
    0x6f0f_12c0, // 21
    0x6f0e_70e0, // 22
    0x6f0f_1150, // 23
    0x6f0e_7050, // 24
    0x6f0e_7030, // 25
    0x6f0f_17a0, // 26
    0x6f0f_18d0, // 27
    0x6f0f_1750, // 28
    0x6f0f_1a30, // 29
    0x6f0f_1b60, // 30
    0x6f0f_1910, // 31
    0x6f0f_1a40, // 32
    0x6f0e_5690, // 33
    0x6f0e_5660, // 34
    0x6f0e_5760, // 35
    0x6f0e_5140, // 36
    0x6f0e_57e0, // 37
    0x6f0e_5840, // 38
    0x6f0e_5970, // 39
    0x6f0e_5990, // 40
    0x6f0e_5980, // 41
    0x6f0e_bab0, // 42
    0x6f0e_bb00, // 43
    0x6f0e_8970, // 44
];

/// OGL 派生表活档读取（45×u32）。
pub fn read_ogl_vtable_slots(image: &PeImage<'_>) -> Option<[u32; 45]> {
    let mut out = [0u32; 45];
    let base = image.va_to_rva(GL_VTABLE_VA)?;
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = image.read_u32(base + (i * 4) as u32)?;
    }
    Some(out)
}

/// CGxDevice 基表单槽活档读取。
pub fn read_cgx_base_slot(image: &PeImage<'_>, slot: usize) -> Option<u32> {
    let rva = image.va_to_rva(CGX_BASE_VTABLE_VA)?;
    image.read_u32(rva + (slot * 4) as u32)
}
