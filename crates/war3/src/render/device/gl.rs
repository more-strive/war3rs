//! CGxDeviceOpenGL 后端形状（GL 活路径优先——状态层等价重建面）。
//!
//! 消费证据（全部在库，零桥）：
//! - **E-0106 §⑨/§⑪**（落码 [`crate::devchain`]，只读消费）：OGL 派生表
//!   45 槽全量（[`devchain::OGL_VTABLE_SLOTS`]）、槽1 渲染状态 apply 五态
//!   switch（`FUN_6f0ea310`）、构造/析构/对象大小/断言串（E-0142 对照锚）。
//! - **E-0011**：OPENGL32.dll 静态导入面=GL 调用词汇表语义清单锚（wgl 上下文
//!   族/固定管线状态族/顶点数组路径/读回面；`glBegin`/`glEnd` 不在面）。
//! - **E-0142**：CGxDeviceOpenGL=选配后端（默认 D3D），对象 0xbfcB。
//!
//! 建模口径：wgpu 不表达的固定管线语义**按状态层等价重建**——本结构把槽位
//! 语义落成 [`GlCall`] 命令记录（状态层等价物），不声明 wgpu 映射、不冒充真
//! GL 上下文（wgl 上下文族属真机路径，未取证面不实现）。

use crate::devchain::{
    self, render_state_op, BackendKind, RenderStateOp, StateSlot, STATE_SLOTS,
};
use crate::render::device::CGxDevice;

/// CGxDeviceOpenGL 后端（形状级；字段为原版持久结构镜像的**建模投影**）。
///
/// 派生表锚（E-0106 §⑪/E-0174）：槽0=纹理上传/槽1=状态 apply/槽3=总装/
/// 槽5=模式重切换/槽7=gamma 应用体/槽15=清屏色/槽17=帧呈现（基表槽17=帧调度，
/// 基类调度/派生呈现分工）。
pub struct CGxDeviceOpenGL {
    /// 状态层命令记录（wgpu 不表达的固定管线语义的等价重建面；消费方可换成
    /// 真 GL 绑定——E-0011 导入面为词汇表锚）。
    pub log: Vec<GlCall>,
    /// A 栈（目标态）镜像：this+0x52c，步长 0x14×5 槽（E-0106 §⑨；值源=
    /// 槽1 apply 的读取面）。**写入方未决**（A/B 分配点函数未定位）——字段
    /// 测试可见，生产写入面待证据，不设臆造 API。
    pub a_stack: [StateSlot; STATE_SLOTS],
    /// B 栈（按位取反影子）镜像：this+0x538，步长 0xc×5 槽 {d0,d1,d2}
    /// （E-0106 §⑨；影子语义=`devchain::shadow_slots`）。**分配点未决同上**。
    pub b_stack: [[u32; 3]; STATE_SLOTS],
    /// 脏队列头计数镜像（this+0x28；LIFO 出栈游标）。
    pub queue_count: u32,
    /// 脏队列头容量镜像（this+0x24；`FUN_6f0e4cc0` 取 2 幂，登记例 5→8）。
    pub queue_capacity: u32,
    /// this+0x520 镜像（初始态重放尾写 1；语义未取证）。
    pub field_520: u32,
    /// this+0xbe0 镜像（初始态重放雾段前写 0；语义未取证）。
    pub field_be0: u32,
    /// 8 灯使能镜像 this+0x4c8..（步长 4；初始态重放逐灯写 1，E-0022）。
    pub light_enable_4c8: [u32; 8],
    /// 设备激活位镜像 this+0x9c（≠0=就绪；E-0175 E4。**写方未决沿留**——
    /// 字段测试可见，生产写入面待证据）。
    pub active: bool,
    /// gamma 缓存字段镜像 this+0xd8（getter `devchain::GAMMA_GETTER`/
    /// 存值器 `devchain::GAMMA_SETTER` 同字段，E-0056 事实①）。
    pub gamma_cache: f32,
    /// rand 注入源（CRT rand 序列属运行期实现面——模型边界=注入；`None`=
    /// 未接线，ramp 落点跳过不冒充 rand 序列）。
    pub rand_source: Option<crate::render::device::gamma::GammaRand>,
}

impl CGxDeviceOpenGL {
    /// 空后端（A 栈全零、无脏标记、未激活、gamma 缓存 0、无 rand 注入——
    /// 与 FUN_6f0e5270 初始化序不同源，见 [`initial_state::apply_initial_state`]；
    /// 本构造仅建模容器）。
    pub fn new() -> Self {
        Self {
            log: Vec::new(),
            a_stack: [StateSlot {
                d0: 0,
                d1: 0,
                d2: 0,
                dirty: false,
            }; STATE_SLOTS],
            b_stack: [[0; 3]; STATE_SLOTS],
            queue_count: 0,
            queue_capacity: 0,
            field_520: 0,
            field_be0: 0,
            light_enable_4c8: [0; 8],
            active: false,
            gamma_cache: 0.0,
            rand_source: None,
        }
    }

    /// 脏队列初始化（`FUN_6f0e5270` 模型，E-0106 §⑨ 摘要转录）：容量=
    /// `devchain::dirty_pow2_ceil(5)`=8；count=5；A 栈逐槽置脏（值不变）；
    /// B 栈逐槽=~A（按位取反——首刷必触发）。索引数组 idx[i]=i 由 LIFO 遍历
    /// 序承载，不另建模。
    pub fn dirty_queue_init(&mut self) {
        self.queue_capacity = devchain::dirty_pow2_ceil(STATE_SLOTS as u32);
        self.queue_count = STATE_SLOTS as u32;
        for i in 0..STATE_SLOTS {
            self.a_stack[i].dirty = true;
            self.b_stack[i] = [!self.a_stack[i].d0, !self.a_stack[i].d1, !self.a_stack[i].d2];
        }
    }

    /// 设备层 flush 面（`FUN_6f0e54f0` 语义域）：LIFO 出栈派发（脏∧A≠B）→
    /// 虚调槽1（本体 [`CGxDevice::render_state_apply`]）→ B←A → 清脏。
    /// 队列模型单一事实源=`devchain::dirty_flush_lifo`（零复制）。
    /// 原版调用点四（`devchain::DIRTY_FLUSH_SITES`）=[`initial_state::FlushSite`]。
    pub fn flush_render_state(&mut self) {
        let dispatched = devchain::dirty_flush_lifo(&mut self.a_stack, &mut self.b_stack);
        for idx in dispatched {
            self.render_state_apply(idx);
        }
        self.queue_count = 0;
    }

    /// 槽1 单态 apply（`FUN_6f0ea310` switch 转录）：值读 A 栈
    /// `this+0x52c+idx*0x14` 的 d0；idx≥5（无登记态）=体 default → 空转。
    fn apply_slot1(&mut self, idx: u32) {
        let Some(op) = render_state_op(idx) else {
            return; // switch default：无 GL 调用（含 Noop 态4）
        };
        let slot = idx as usize;
        // A 栈槽内偏移 = this+0x52c + idx*0x14（步长 `devchain::A_SLOT_STRIDE`）。
        let raw = self.a_stack[slot].d0;
        match op {
            RenderStateOp::PolygonOffset => {
                // case 0：f32 读位；≠0 → glPolygonOffset(f×−16.0, −1.0f) +
                // glEnable(GL_POLYGON_OFFSET_FILL)；=0 → glDisable(同常量)。
                let value = f32::from_bits(raw);
                if value != 0.0 {
                    self.log.push(GlCall::PolygonOffset {
                        slope_scaled: value * devchain::POLY_OFFSET_SLOPE_FACTOR,
                    });
                    self.log.push(GlCall::Enable(devchain::GL_POLYGON_OFFSET_FILL));
                } else {
                    self.log.push(GlCall::Disable(devchain::GL_POLYGON_OFFSET_FILL));
                }
            }
            RenderStateOp::MaterialAmbientDiffuse => {
                // case 1：glMaterialfv(0x408, 0x1602, u32 逐字节×1/255)。
                self.log.push(GlCall::Materialfv {
                    pname: devchain::GL_AMBIENT_AND_DIFFUSE,
                    params: material_params(raw),
                });
            }
            RenderStateOp::MaterialAmbient => {
                // case 2：同构 GL_AMBIENT 0x1600。
                self.log.push(GlCall::Materialfv {
                    pname: devchain::GL_AMBIENT,
                    params: material_params(raw),
                });
            }
            RenderStateOp::BlendToggle => {
                // case 3：GL_BLEND 0xba1 开关。
                if raw != 0 {
                    self.log.push(GlCall::Enable(devchain::GL_BLEND));
                } else {
                    self.log.push(GlCall::Disable(devchain::GL_BLEND));
                }
            }
            RenderStateOp::Noop => {} // case 4（default）：空转
        }
    }
}

impl Default for CGxDeviceOpenGL {
    fn default() -> Self {
        Self::new()
    }
}

/// glMaterialfv 参数投影（`FUN_6f0ea310` case 1/2 转录）：u32 四字节
/// `[(v>>16)&0xff, (v>>8)&0xff, v&0xff, (v>>24)&0xff]` ×1/255。
/// 通道名语义（RGBA/BGRA 打包序）不作声明——只转录字节投影。
pub fn material_params(v: u32) -> [f32; 4] {
    const SCALE: f32 = 1.0 / 255.0;
    [
        ((v >> 16) & 0xff) as f32 * SCALE,
        ((v >> 8) & 0xff) as f32 * SCALE,
        (v & 0xff) as f32 * SCALE,
        ((v >> 24) & 0xff) as f32 * SCALE,
    ]
}

/// 槽位标记事件（体语义未开槽位的形状级记录——**非 GL 调用还原**）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotEvent {
    /// 槽0：纹理上传（实参形状未取证）。
    TexUpload,
    /// 槽3：设备总装（总装序归初始态重放消费面）。
    Assemble,
    /// 槽5：模式重切换（实参形状未取证）。
    ModeReswitch,
    /// 槽17：帧呈现标记（体语义未开）。
    Frame,
    /// GL 初始态收尾的纹理/矩阵初始化嫌疑体 `FUN_6f0f0a90`（E-0022 收尾三连
    /// 第三环；体语义未开——形状级标记沿留）。
    InitialTailMarker,
}

/// 状态层命令记录（GL 调用=状态层等价物；词汇表锚=E-0011 导入面）。
/// （SetDeviceGammaRamp 携带 1536B ramp——仅 Clone，不 Copy。）
#[derive(Debug, Clone, PartialEq)]
pub enum GlCall {
    /// `glPolygonOffset(slope_scaled, −1.0)`（槽1 态0；units 固定
    /// `devchain::POLY_OFFSET_UNITS`）。
    PolygonOffset {
        slope_scaled: f32,
    },
    /// `glMaterialfv(GL_FRONT_AND_BACK 0x408, pname, params)`（槽1 态1/2；
    /// face 固定 `devchain::GL_FRONT_AND_BACK`，不在记录中重复）。
    Materialfv {
        pname: u32,
        params: [f32; 4],
    },
    /// `glEnable(cap)`。
    Enable(u32),
    /// `glDisable(cap)`。
    Disable(u32),
    /// `glLightModelfv(GL_LIGHT_MODEL_AMBIENT 0xb53, params)`（E-0022 初始态
    /// 环境光面）。
    LightModelFv {
        params: [f32; 4],
    },
    /// `glLightfv(light, pname, params)`（E-0022 8 灯循环：
    /// GL_SPOT_DIRECTION/GL_POSITION/GL_DIFFUSE/GL_SPECULAR）。
    LightFv {
        light: u32,
        pname: u32,
        params: [f32; 4],
    },
    /// `glLightf(light, pname, value)`（8 灯循环：GL_CONSTANT/GL_LINEAR
    /// _ATTENUATION）。
    LightF {
        light: u32,
        pname: u32,
        value: f32,
    },
    /// `glFogi(GL_FOG_MODE 0xb65, 表值)`（E-0022 雾模式查表
    /// DAT_6fb66c60——**表值未取证**，只记索引）。
    FogModeTable {
        index: u32,
    },
    /// `glFogf(pname, value)`（GL_FOG_START/END/DENSITY，E-0056 勘误后映射）。
    FogF {
        pname: u32,
        value: f32,
    },
    /// `glFogfv(GL_FOG_COLOR 0xb66, params)`（与光模型环境同源 RGBA 块）。
    FogFv {
        params: [f32; 4],
    },
    /// `glDepthFunc(cmp)`（数值转录：0x203/0x207；gl.h 公开对照见
    /// initial_state 模块注）。
    DepthFunc(u32),
    /// `glDepthMask(flag)`。
    DepthMask(bool),
    /// `glDrawBuffer(buf)`（0x404/0x405，E-0056 已证 GL_FRONT/GL_BACK）。
    DrawBuffer(u32),
    /// `glEnableClientState(cap)`（0x8074=GL_VERTEX_ARRAY）。
    EnableClientState(u32),
    /// `glTexGeni(coord, GL_TEXTURE_GEN_MODE, GL_SPHERE_MAP)`。
    TexGeni {
        coord: u32,
        pname: u32,
        param: u32,
    },
    /// `glColorMaterial(face, mode)`（0x408, 0x1602）。
    ColorMaterial {
        face: u32,
        mode: u32,
    },
    /// `SetDeviceGammaRamp(hdc=this+0x57c, ramp)`（GDI32；E-0175 E2/E-0022：
    /// GL 版 gamma 应用落点——灰度 ramp 三通道同值； hdc 镜像域不在记录中
    /// 重复，见 `devchain::GAMMA_RAMP_OFF` 布局面）。
    SetDeviceGammaRamp {
        ramp: Box<crate::render::device::gamma::GrayRamp>,
    },
    /// 槽15 清屏色实参记录（0x6f0e66f0 体语义未开——只记实参面
    /// 0xff000000，E-0142 事实C）。
    ClearColor(u32),
    /// 槽位标记（体语义未开槽位的形状级事件——**非 GL 调用还原**）。
    SlotEvent(SlotEvent),
}

impl CGxDevice for CGxDeviceOpenGL {
    fn kind(&self) -> BackendKind {
        BackendKind::OpenGL
    }

    fn tex_upload(&mut self) {
        // 槽0：GL 纹理上传唯一入口（devchain::FN_GL_TEX_UPLOAD）；实参形状
        // 未取证——形状级标记（E-0046 wrap/0x812f 语义域在 render::texture）。
        self.log.push(GlCall::SlotEvent(SlotEvent::TexUpload));
    }

    fn render_state_apply(&mut self, idx: u32) {
        self.apply_slot1(idx);
    }

    fn assemble(&mut self) {
        // 槽3：设备总装（0x6f0e74e0）；总装序（像素格式/wgl 上下文/扩展探测/
        // GL 初始态重放）归初始态重放刀消费 E-0022——此处形状级标记。
        self.log.push(GlCall::SlotEvent(SlotEvent::Assemble));
    }

    fn mode_reswitch(&mut self) {
        // 槽5：模式重切换（devchain::FN_MODE_RETRY 语义域）；实参形状未取证。
        self.log.push(GlCall::SlotEvent(SlotEvent::ModeReswitch));
    }

    fn gamma_apply(&mut self, gamma_f: f32, force: bool) {
        // 槽7：GL 派生应用体（devchain::GAMMA_APPLY_BODY 0x6f0e7750）语义
        // 落码=gamma 模块（E-0106 §⑩/E-0175 五项消费）。
        crate::render::device::gamma::apply_gamma_model(
            &mut self.active,
            &mut self.gamma_cache,
            self.rand_source.as_mut(),
            |ramp| self.log.push(GlCall::SetDeviceGammaRamp { ramp }),
            gamma_f,
            force,
        );
    }

    fn clear(&mut self, color: u32) {
        // 槽15：清屏色落点（三表同址 0x6f0e66f0）；体语义未开，实参面为证。
        self.log.push(GlCall::ClearColor(color));
    }

    fn frame(&mut self) {
        // 槽17：GL 帧呈现循环（0x6f0f0cc0 wglSwapLayerBuffers/glFinish+截图
        // 分支，E-0174 D1）；体语义未开——形状级标记。
        self.log.push(GlCall::SlotEvent(SlotEvent::Frame));
    }
}
