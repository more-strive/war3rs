//! GL 初始态重放（`FUN_6f0ea500` 语义域 → 状态层初始态 apply）+ 脏队列
//! flush 四点对齐（E-0022 主数据源 + E-0106 §⑨ 已落码 devchain 模型消费）。
//!
//! 消费证据（全部在库，零桥）：
//! - **E-0022**（伪码全文 `evidence/summaries/e0022-close-pseudo.txt`）：
//!   `FUN_6f0ea500`=GL 初始状态重放——glLightModelfv(0xb53)→8 灯循环
//!   （this+0x3ac 起步长 0x24：spot 方向/位置（方向型负向量归一化/点型 w=1）/
//!   使能开关/diffuse/specular/衰减）→雾（mode 查表 DAT_6fb66c60+start/end/
//!   density/color 同源 RGBA）→深度/呈现态（FUN_6f0ea2a0(n) 取态）→缺省开列
//!   →this+0x520=1→收尾三连 {FUN_6f0e5270 脏队列初始化/FUN_6f0e54f0 flush/
//!   FUN_6f0f0a90 纹理矩阵嫌疑}。GL 常量语义=E-0056 事实⑥ gl.h 公开对照
//!   （0xb50/0xb60/0xb57/0xb71/0xc11/0x8037/0x404/0x405 八项已证）+其余
//!   GL 1.1 公开值（E-0022 高置信标注）。
//! - **E-0056 事实⑥勘误**：雾参数标签轮换正——0xb62=GL_FOG_DENSITY、
//!   0xb63=GL_FOG_START、0xb64=GL_FOG_END（E-0022 原标签作废）。
//! - **E-0106 §⑨**（落码 `crate::devchain`，只读消费）：脏队列模型
//!   （A/B 影子/LIFO flush/五态 RenderStateOp）与 flush 点四处。
//! - **E-0011**：GL 导入面=词汇表锚。
//!
//! 建模口径：本模块是 E-0022 重放序的**状态层等价重建**——逐调用转录为
//! [`GlCall`] 记录；取态函数（FUN_6f0ea2a0/FUN_6f0ea2d0）体未开，其**查询
//! 结果**作为建模输入（[`PresentStates`]）；查表值未取证的项只记索引不记
//! 值（[`GlCall::FogModeTable`]）。原版持久结构字段偏移全按 E-0022 字段
//! 清单（0x3ac 灯源/0x4c8 灯使能/0x4e8-0x4ec 衰减/0x4f0-0x4fc 雾/
//! 0x500-0x503 环境 RGBA/0x520/0x574 DepthMask）。

use crate::render::device::gl::{CGxDeviceOpenGL, GlCall, SlotEvent};

// ---------------------------------------------------------------------------
// GL 常量（E-0022 伪码立即数；语义名按公开 gl.h——E-0056 事实⑥同方法论）
// ---------------------------------------------------------------------------

/// GL_LIGHT_MODEL_AMBIENT（0xb53）。
pub const GL_LIGHT_MODEL_AMBIENT: u32 = 0x0b53;
/// GL_LIGHT0（0x4000；8 灯循环 GL_LIGHT0+i）。
pub const GL_LIGHT0: u32 = 0x4000;
/// GL_POSITION（0x1203）。
pub const GL_POSITION: u32 = 0x1203;
/// GL_SPOT_DIRECTION（0x1202）。
pub const GL_SPOT_DIRECTION: u32 = 0x1202;
/// GL_DIFFUSE（0x1200）。
pub const GL_DIFFUSE: u32 = 0x1200;
/// GL_SPECULAR（0x1201）。
pub const GL_SPECULAR: u32 = 0x1201;
/// GL_CONSTANT_ATTENUATION（0x1208）。
pub const GL_CONSTANT_ATTENUATION: u32 = 0x1208;
/// GL_LINEAR_ATTENUATION（0x1209）。
pub const GL_LINEAR_ATTENUATION: u32 = 0x1209;
/// GL_FOG_MODE（0xb65）。
pub const GL_FOG_MODE: u32 = 0x0b65;
/// GL_FOG_DENSITY（0xb62；E-0056 勘误后）。
pub const GL_FOG_DENSITY: u32 = 0x0b62;
/// GL_FOG_START（0xb63；E-0056 勘误后）。
pub const GL_FOG_START: u32 = 0x0b63;
/// GL_FOG_END（0xb64；E-0056 勘误后）。
pub const GL_FOG_END: u32 = 0x0b64;
/// GL_FOG_COLOR（0xb66）。
pub const GL_FOG_COLOR: u32 = 0x0b66;
/// GL_LIGHTING（0xb50；E-0056 已证）。
pub const GL_LIGHTING: u32 = 0x0b50;
/// GL_FOG（0xb60；E-0056 已证）。
pub const GL_FOG: u32 = 0x0b60;
/// GL_CULL_FACE（0xb44；E-0056 已证）。
pub const GL_CULL_FACE: u32 = 0x0b44;
/// GL_DEPTH_TEST（0xb71；E-0056 已证）。
pub const GL_DEPTH_TEST: u32 = 0x0b71;
/// GL_VERTEX_ARRAY（0x8074）。
pub const GL_VERTEX_ARRAY: u32 = 0x8074;
/// GL_S（0x2000）。
pub const GL_S: u32 = 0x2000;
/// GL_T（0x2001）。
pub const GL_T: u32 = 0x2001;
/// GL_TEXTURE_GEN_MODE（0x2500）。
pub const GL_TEXTURE_GEN_MODE: u32 = 0x2500;
/// GL_SPHERE_MAP（0x2402）。
pub const GL_SPHERE_MAP: u32 = 0x2402;
/// GL_COLOR_MATERIAL（0xb57；E-0056 已证）。
pub const GL_COLOR_MATERIAL: u32 = 0x0b57;
/// GL_SCISSOR_TEST（0xc11；E-0056 已证）。
pub const GL_SCISSOR_TEST: u32 = 0x0c11;
/// GL_FRONT（0x404；E-0056 已证）。
pub const GL_FRONT: u32 = 0x0404;
/// GL_BACK（0x405；E-0056 已证）。
pub const GL_BACK: u32 = 0x0405;
/// 深度比较态≠0 的 glDepthFunc 实参（数值转录 0x207−0x4）。
pub const DEPTH_FUNC_STATE_ON: u32 = 0x203;
/// 深度比较态==0 的 glDepthFunc 实参（0x207）。
pub const DEPTH_FUNC_STATE_OFF: u32 = 0x207;
/// 字节→f32 换算常量（原版体 ×0.003921569=f32(1/255)）。
pub const BYTE_TO_F32: f32 = 1.0 / 255.0;

// ---------------------------------------------------------------------------
// 初始态输入（原版持久结构投影；取态结果作为建模输入——取态体未开）
// ---------------------------------------------------------------------------

/// 单灯源数据（this+0x3ac+i*0x24 步长 0x24 域；E-0022 字段清单）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InitLightSource {
    /// 使能旗（i32@+0x3a8+i*0x24）：==0→glDisable(GL_LIGHT0+i)，≠0→glEnable。
    pub enable_flag: i32,
    /// 类型旗（i32@+0x3ac+i*0x24）：==0→方向型（负向量归一化，w=0），
    /// ≠0→点型（原向量，w=1）。
    pub kind_flag: i32,
    /// 位置/方向三分量（f32@+0x3b0/+0x3b4/+0x3b8，内存序）。
    pub pos: [f32; 3],
    /// diffuse 四字节（u8@+0x3bc..+0x3bf，内存序 [bc,bd,be,bf]）。
    pub diffuse_bytes: [u8; 4],
    /// diffuse 强度（f32@+0x3c4；参数=字节×强度×1/255）。
    pub diffuse_intensity: f32,
    /// specular 四字节（u8@+0x3c0..+0x3c3，内存序 [c0,c1,c2,c3]）。
    pub specular_bytes: [u8; 4],
    /// specular 强度（f32@+0x3c8）。
    pub specular_intensity: f32,
}

/// 深度/呈现态查询结果（FUN_6f0ea2a0(n)/FUN_6f0ea2d0 **体未开**——只建
/// 查询结果面，不建查询函数）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PresentStates {
    /// FUN_6f0ea2a0(0)：GL_LIGHTING(0xb50) 使能态。
    pub lighting: bool,
    /// FUN_6f0ea2d0()：GL_FOG(0xb60) 使能态。
    pub fog: bool,
    /// FUN_6f0ea2a0(2)：深度比较修正态（≠0→0x203/==0→0x207）。
    pub depth_compare: bool,
    /// FUN_6f0ea2a0(4)：GL_CULL_FACE(0xb44) 使能态。
    pub cull_face: bool,
    /// FUN_6f0ea2a0(5)：glDrawBuffer 态（≠0→0x405 GL_BACK/==0→0x404 GL_FRONT）。
    pub draw_back: bool,
}

/// GL 初始态重放输入（原版持久结构的建模投影；字段偏移见各域 doc）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeviceInitState {
    /// 环境 RGBA 四字节（u8@+0x500..+0x503，内存序 [b500,b501,b502,b503]）。
    pub ambient_bytes: [u8; 4],
    /// 8 灯源（this+0x3ac 起步长 0x24，E-0022）。
    pub lights: [InitLightSource; 8],
    /// GL 常量衰减（f32@+0x4e8，8 灯共享）。
    pub const_attenuation: f32,
    /// GL 线性衰减（f32@+0x4ec，8 灯共享）。
    pub linear_attenuation: f32,
    /// 雾模式查表索引（this+0x4f0；表 DAT_6fb66c60 值未取证——只记索引）。
    pub fog_mode_index: u32,
    /// 雾起始（f32@+0x4f4；E-0056 勘误后映射 GL_FOG_START）。
    pub fog_start: f32,
    /// 雾终止（f32@+0x4f8；GL_FOG_END）。
    pub fog_end: f32,
    /// 雾浓度（f32@+0x4fc；GL_FOG_DENSITY）。
    pub fog_density: f32,
    /// 深度掩码（u8@+0x574；≠0→true）。
    pub depth_mask: u8,
    /// 深度/呈现态查询结果（取态函数体未开）。
    pub present_states: PresentStates,
}

/// flush 点四处（E-0106 §⑨ `devchain::DIRTY_FLUSH_SITES` 语义对齐）：
/// GL 初始态/场景刷新包装（ead80+ac20+aa60+eb230+54f0 组合）/8 灯装配/
/// FUN_6f0ef910。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlushSite {
    /// 0x6f0ea500（GL 初始态重放尾；本模块 [`apply_initial_state`] 对应点）。
    InitialState,
    /// 0x6f0eaa30（场景刷新包装组合序）。
    SceneRefresh,
    /// 0x6f0ef590（8 灯装配；兼 gamma 重应用点，归 gamma 模型刀）。
    EightLights,
    /// 0x6f0ef910。
    Tail,
}

impl FlushSite {
    /// 原版 VA（与 `devchain::DIRTY_FLUSH_SITES` 逐位对齐）。
    pub fn va(self) -> u32 {
        crate::devchain::DIRTY_FLUSH_SITES[self as usize]
    }
}

// ---------------------------------------------------------------------------
// 重放序（FUN_6f0ea500 逐段转录）
// ---------------------------------------------------------------------------

/// 环境色彩参数投影（伪码块 A 转录）：`[b502, b501, b500, b503]×1/255`。
///
/// 勘误候选注记：伪码显示 glLightModelfv 传 &local_48 块，而 E-0022 登记
/// 记载=字节×1/255 块（与 glFogfv(&local_58) 同源）——两读法存在 Ghidra 栈
/// 块选址歧义；本模型按 E-0022 登记载荷实现（登记优先），歧义沿留。
pub fn ambient_color_params(ambient_bytes: &[u8; 4]) -> [f32; 4] {
    [
        f32::from(ambient_bytes[2]) * BYTE_TO_F32,
        f32::from(ambient_bytes[1]) * BYTE_TO_F32,
        f32::from(ambient_bytes[0]) * BYTE_TO_F32,
        f32::from(ambient_bytes[3]) * BYTE_TO_F32,
    ]
}

/// 灯位置投影（伪码逐值）：方向型=负向量归一化（sum 双精度/sqrt/取倒数后
/// f32 乘，w=0）；点型=原向量 w=1。
pub fn light_position(light: &InitLightSource) -> [f32; 4] {
    if light.kind_flag == 0 {
        let neg = [-light.pos[0], -light.pos[1], -light.pos[2]];
        // 伪码：平方和+0.0 在 double 域，sqrt 后取倒数。
        let sum = (neg[0] as f64 * neg[0] as f64
            + neg[1] as f64 * neg[1] as f64
            + neg[2] as f64 * neg[2] as f64)
            + 0.0;
        let inv = (1.0 / sum.sqrt()) as f32;
        [neg[0] * inv, neg[1] * inv, neg[2] * inv, inv * 0.0]
    } else {
        [light.pos[0], light.pos[1], light.pos[2], 1.0]
    }
}

/// 灯 diffuse/specular 参数投影（伪码逐值；两色投影同构，差异仅在读取的
/// 源偏移域——diffuse=+0x3bc..、specular=+0x3c0..，由调用方传对应字节序）：
/// `[bytes[2], bytes[1], bytes[0], bytes[3]]×intensity×1/255`。
pub fn light_color_params(bytes: &[u8; 4], intensity: f32) -> [f32; 4] {
    let scale = intensity * BYTE_TO_F32;
    [
        f32::from(bytes[2]) * scale,
        f32::from(bytes[1]) * scale,
        f32::from(bytes[0]) * scale,
        f32::from(bytes[3]) * scale,
    ]
}

impl CGxDeviceOpenGL {
    /// GL 初始态重放（`FUN_6f0ea500` 逐段转录；E-0022 主数据源）：
    ///
    /// 1. glLightModelfv(GL_LIGHT_MODEL_AMBIENT, 环境 RGBA 投影)；
    /// 2. 8 灯循环（GL_LIGHT0+i，步长 0x24 源域）：spot 方向 {0,0,0}→位置
    ///    （类型分流）→使能开关→diffuse→specular→this+0x4c8+i=1→衰减两参
    ///    （this+0x4e8/+0x4ec 共享）；
    /// 3. this+0xbe0=0 → 雾五连（mode 查表/start/end/density/color 同源块）；
    /// 4. 深度/呈现态六连（lighting/fog/depthFunc 修正/depthMask/cull/
    ///    drawBuffer）；
    /// 5. 缺省开列八连（depthTest/vertexArray/texGen S,T sphereMap/
    ///    colorMaterial 使能+glColorMaterial/scissor/polygonOffsetFill）；
    /// 6. this+0x520=1；
    /// 7. 收尾三连：脏队列初始化（FUN_6f0e5270 模型）→flush
    ///    （FUN_6f0e54f0=[`CGxDeviceOpenGL::flush_render_state`]，派发即落
    ///    槽1 apply）→纹理/矩阵嫌疑体标记（FUN_6f0f0a90 体未开）。
    ///
    /// 未建模沿留：光区前后括号调用 FUN_6f0f0f30/FUN_6f1aa2b0（this+0x13c，
    /// 体未开）不产生记录。
    pub fn apply_initial_state(&mut self, state: &DeviceInitState) {
        // ① 环境光面。
        self.log.push(GlCall::LightModelFv {
            params: ambient_color_params(&state.ambient_bytes),
        });
        // ② 8 灯循环。
        for (i, light) in state.lights.iter().enumerate() {
            let light_id = GL_LIGHT0 + i as u32;
            // spot 方向 {0,0,0}（&local_48 块前三分量；GL 读三参）。
            self.log.push(GlCall::LightFv {
                light: light_id,
                pname: GL_SPOT_DIRECTION,
                params: [0.0; 4],
            });
            // 位置（方向型负向量归一化/点型 w=1）。
            self.log.push(GlCall::LightFv {
                light: light_id,
                pname: GL_POSITION,
                params: light_position(light),
            });
            // 使能开关（+0x3a8 旗）。
            if light.enable_flag == 0 {
                self.log.push(GlCall::Disable(light_id));
            } else {
                self.log.push(GlCall::Enable(light_id));
            }
            // diffuse（+0x3bc..+0x3bf 字节 × +0x3c4 强度 × 1/255）。
            self.log.push(GlCall::LightFv {
                light: light_id,
                pname: GL_DIFFUSE,
                params: light_color_params(&light.diffuse_bytes, light.diffuse_intensity),
            });
            // specular（+0x3c0..+0x3c3 字节 × +0x3c8 强度 × 1/255）。
            self.log.push(GlCall::LightFv {
                light: light_id,
                pname: GL_SPECULAR,
                params: light_color_params(&light.specular_bytes, light.specular_intensity),
            });
            // this+0x4c8+i = 1（灯使能镜像域，E-0022 字段清单）。
            self.light_enable_4c8[i] = 1;
            // 衰减两参（this+0x4e8/+0x4ec 共享）。
            self.log.push(GlCall::LightF {
                light: light_id,
                pname: GL_CONSTANT_ATTENUATION,
                value: state.const_attenuation,
            });
            self.log.push(GlCall::LightF {
                light: light_id,
                pname: GL_LINEAR_ATTENUATION,
                value: state.linear_attenuation,
            });
        }
        // ③ 雾段。
        self.field_be0 = 0;
        self.log.push(GlCall::FogModeTable {
            index: state.fog_mode_index,
        });
        self.log.push(GlCall::FogF {
            pname: GL_FOG_START,
            value: state.fog_start,
        });
        self.log.push(GlCall::FogF {
            pname: GL_FOG_END,
            value: state.fog_end,
        });
        self.log.push(GlCall::FogF {
            pname: GL_FOG_DENSITY,
            value: state.fog_density,
        });
        self.log.push(GlCall::FogFv {
            params: ambient_color_params(&state.ambient_bytes),
        });
        // ④ 深度/呈现态六连（取态结果=建模输入）。
        let ps = &state.present_states;
        if ps.lighting {
            self.log.push(GlCall::Enable(GL_LIGHTING));
        } else {
            self.log.push(GlCall::Disable(GL_LIGHTING));
        }
        if ps.fog {
            self.log.push(GlCall::Enable(GL_FOG));
        } else {
            self.log.push(GlCall::Disable(GL_FOG));
        }
        self.log.push(GlCall::DepthFunc(if ps.depth_compare {
            DEPTH_FUNC_STATE_ON
        } else {
            DEPTH_FUNC_STATE_OFF
        }));
        self.log.push(GlCall::DepthMask(state.depth_mask != 0));
        if ps.cull_face {
            self.log.push(GlCall::Enable(GL_CULL_FACE));
        } else {
            self.log.push(GlCall::Disable(GL_CULL_FACE));
        }
        self.log.push(GlCall::DrawBuffer(if ps.draw_back {
            GL_BACK
        } else {
            GL_FRONT
        }));
        // ⑤ 缺省开列八连（E-0022「缺省开列」原文序）。
        self.log.push(GlCall::Enable(GL_DEPTH_TEST));
        self.log.push(GlCall::EnableClientState(GL_VERTEX_ARRAY));
        self.log.push(GlCall::TexGeni {
            coord: GL_S,
            pname: GL_TEXTURE_GEN_MODE,
            param: GL_SPHERE_MAP,
        });
        self.log.push(GlCall::TexGeni {
            coord: GL_T,
            pname: GL_TEXTURE_GEN_MODE,
            param: GL_SPHERE_MAP,
        });
        self.log.push(GlCall::Enable(GL_COLOR_MATERIAL));
        self.log.push(GlCall::ColorMaterial {
            face: crate::devchain::GL_FRONT_AND_BACK,
            mode: crate::devchain::GL_AMBIENT_AND_DIFFUSE,
        });
        self.log.push(GlCall::Enable(GL_SCISSOR_TEST));
        self.log
            .push(GlCall::Enable(crate::devchain::GL_POLYGON_OFFSET_FILL));
        // ⑥ this+0x520=1。
        self.field_520 = 1;
        // ⑦ 收尾三连：脏队列初始化 → flush（派发即槽1 apply）→ 尾嫌疑标记。
        self.dirty_queue_init();
        self.flush_render_state();
        self.log
            .push(GlCall::SlotEvent(SlotEvent::InitialTailMarker));
    }
}
