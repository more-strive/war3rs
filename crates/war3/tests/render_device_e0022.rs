//! E-0022 消费检查：GL 初始态重放序 + 脏队列 flush 接入设备层。
//!
//! 期望值取自 docs/evidence/e0022.md（FUN_6f0ea500 伪码全文
//! `evidence/summaries/e0022-close-pseudo.txt`）、e0022.md 增补节/E-0106 §⑨
//! （脏队列定案+flush 四点）、e0056.md 事实⑥（雾参数勘误+GL 常量对照），
//! 不从实现输出倒推。模型测试全绿为硬口径；无头面不涉 War3.exe。

use war3::devchain::{
    DIRTY_FLUSH_SITES, GL_AMBIENT_AND_DIFFUSE, GL_BLEND, GL_FRONT_AND_BACK, GL_POLYGON_OFFSET_FILL,
};
use war3::render::device::gl::{CGxDeviceOpenGL, GlCall, SlotEvent};
use war3::render::device::initial_state::{
    ambient_color_params, light_color_params, light_position, DeviceInitState, FlushSite,
    InitLightSource, PresentStates, BYTE_TO_F32, DEPTH_FUNC_STATE_OFF, DEPTH_FUNC_STATE_ON,
    GL_BACK, GL_COLOR_MATERIAL, GL_CONSTANT_ATTENUATION, GL_CULL_FACE, GL_DEPTH_TEST, GL_DIFFUSE,
    GL_FOG, GL_FOG_DENSITY, GL_FOG_END, GL_FOG_START, GL_FRONT, GL_LIGHT0, GL_LIGHTING,
    GL_LIGHT_MODEL_AMBIENT, GL_LINEAR_ATTENUATION, GL_POSITION, GL_S, GL_SCISSOR_TEST, GL_SPECULAR,
    GL_SPHERE_MAP, GL_SPOT_DIRECTION, GL_T, GL_TEXTURE_GEN_MODE, GL_VERTEX_ARRAY,
};

/// 全零初始态（含全零灯源与全假呈现态）。
fn zero_state() -> DeviceInitState {
    DeviceInitState {
        ambient_bytes: [0; 4],
        lights: [InitLightSource {
            enable_flag: 0,
            kind_flag: 0,
            pos: [0.0; 3],
            diffuse_bytes: [0; 4],
            diffuse_intensity: 0.0,
            specular_bytes: [0; 4],
            specular_intensity: 0.0,
        }; 8],
        const_attenuation: 0.0,
        linear_attenuation: 0.0,
        fog_mode_index: 0,
        fog_start: 0.0,
        fog_end: 0.0,
        fog_density: 0.0,
        depth_mask: 0,
        present_states: PresentStates {
            lighting: false,
            fog: false,
            depth_compare: false,
            cull_face: false,
            draw_back: false,
        },
    }
}

/// ① flush 点四处与 devchain 逐位对齐（E-0106 §⑨）。
#[test]
fn flush_sites_alignment() {
    // 常量面锚（E-0022 伪码立即数/GL 1.1 公开值）。
    assert_eq!(GL_LIGHT_MODEL_AMBIENT, 0xb53);
    assert_eq!(GL_LIGHT0, 0x4000);
    assert_eq!(GL_POSITION, 0x1203);
    assert_eq!(GL_SPOT_DIRECTION, 0x1202);
    assert_eq!(GL_DIFFUSE, 0x1200);
    assert_eq!(GL_SPECULAR, 0x1201);
    assert_eq!(GL_CONSTANT_ATTENUATION, 0x1208);
    assert_eq!(GL_LINEAR_ATTENUATION, 0x1209);
    assert_eq!(GL_FOG_START, 0xb63);
    assert_eq!(GL_FOG_END, 0xb64);
    assert_eq!(GL_FOG_DENSITY, 0xb62);
    assert_eq!(GL_FRONT, 0x404);
    assert_eq!(GL_BACK, 0x405);
    assert_eq!(FlushSite::InitialState.va(), DIRTY_FLUSH_SITES[0]);
    assert_eq!(FlushSite::SceneRefresh.va(), DIRTY_FLUSH_SITES[1]);
    assert_eq!(FlushSite::EightLights.va(), DIRTY_FLUSH_SITES[2]);
    assert_eq!(FlushSite::Tail.va(), DIRTY_FLUSH_SITES[3]);
    assert_eq!(DIRTY_FLUSH_SITES[0], 0x6f0e_a500);
    assert_eq!(DIRTY_FLUSH_SITES[1], 0x6f0e_aa30);
    assert_eq!(DIRTY_FLUSH_SITES[2], 0x6f0e_f590);
    assert_eq!(DIRTY_FLUSH_SITES[3], 0x6f0e_f910);
}

/// ② 重放序分段结构：环境→8 灯（每灯 7 记录）→雾 5→呈现态 6→缺省 8→
/// flush 派发→尾标记（E-0022 伪码序转录）。
#[test]
fn initial_state_sequence_structure() {
    let mut dev = CGxDeviceOpenGL::new();
    let mut state = zero_state();
    state.ambient_bytes = [0x10, 0x20, 0x30, 0x40];
    state.fog_mode_index = 2;
    // 8 灯全置非退化方向向量（零向量位置参数=NaN——伪码逐值转录，见 ⑦）。
    for light in &mut state.lights {
        light.pos = [3.0, 0.0, 4.0];
    }
    dev.apply_initial_state(&state);

    // 环境光面（块 A 投影 [b502,b501,b500,b503]×1/255）。
    assert_eq!(
        dev.log[0],
        GlCall::LightModelFv {
            params: ambient_color_params(&[0x10, 0x20, 0x30, 0x40])
        }
    );
    assert_eq!(
        ambient_color_params(&[0x10, 0x20, 0x30, 0x40]),
        [
            0x30 as f32 * BYTE_TO_F32,
            0x20 as f32 * BYTE_TO_F32,
            0x10 as f32 * BYTE_TO_F32,
            0x40 as f32 * BYTE_TO_F32
        ]
    );
    // 8 灯：每灯 7 记录（spot/position/enable/diffuse/specular/衰减×2）。
    for i in 0..8 {
        let base = 1 + i * 7;
        let light_id = GL_LIGHT0 + i as u32;
        assert_eq!(
            dev.log[base],
            GlCall::LightFv {
                light: light_id,
                pname: GL_SPOT_DIRECTION,
                params: [0.0; 4]
            }
        );
        assert_eq!(
            dev.log[base + 1],
            GlCall::LightFv {
                light: light_id,
                pname: GL_POSITION,
                params: [-0.6, 0.0, -0.8, 0.0]
            }
        );
        assert_eq!(dev.log[base + 2], GlCall::Disable(light_id));
        assert_eq!(
            dev.log[base + 5],
            GlCall::LightF {
                light: light_id,
                pname: GL_CONSTANT_ATTENUATION,
                value: 0.0
            }
        );
        assert_eq!(
            dev.log[base + 6],
            GlCall::LightF {
                light: light_id,
                pname: GL_LINEAR_ATTENUATION,
                value: 0.0
            }
        );
        // 灯使能镜像域逐灯写 1（this+0x4c8+i，E-0022）。
        assert_eq!(dev.light_enable_4c8[i], 1);
    }
    // 雾段（57=1+8*7 起）：mode 查表（只记索引）/start/end/density/color。
    let fog = 1 + 8 * 7;
    assert_eq!(dev.log[fog], GlCall::FogModeTable { index: 2 });
    assert_eq!(
        dev.log[fog + 1],
        GlCall::FogF {
            pname: GL_FOG_START,
            value: 0.0
        }
    );
    assert_eq!(
        dev.log[fog + 2],
        GlCall::FogF {
            pname: GL_FOG_END,
            value: 0.0
        }
    );
    assert_eq!(
        dev.log[fog + 3],
        GlCall::FogF {
            pname: GL_FOG_DENSITY,
            value: 0.0
        }
    );
    assert_eq!(
        dev.log[fog + 4],
        GlCall::FogFv {
            params: ambient_color_params(&[0x10, 0x20, 0x30, 0x40])
        }
    );
    // 呈现态六连（全假态：disable/disable/0x207/mask false/disable/0x404）。
    let ps = fog + 5;
    assert_eq!(dev.log[ps], GlCall::Disable(GL_LIGHTING));
    assert_eq!(dev.log[ps + 1], GlCall::Disable(GL_FOG));
    assert_eq!(dev.log[ps + 2], GlCall::DepthFunc(DEPTH_FUNC_STATE_OFF));
    assert_eq!(dev.log[ps + 3], GlCall::DepthMask(false));
    assert_eq!(dev.log[ps + 4], GlCall::Disable(GL_CULL_FACE));
    assert_eq!(dev.log[ps + 5], GlCall::DrawBuffer(GL_FRONT));
    // 缺省开列八连。
    let def = ps + 6;
    assert_eq!(dev.log[def], GlCall::Enable(GL_DEPTH_TEST));
    assert_eq!(dev.log[def + 1], GlCall::EnableClientState(GL_VERTEX_ARRAY));
    assert_eq!(
        dev.log[def + 2],
        GlCall::TexGeni {
            coord: GL_S,
            pname: GL_TEXTURE_GEN_MODE,
            param: GL_SPHERE_MAP
        }
    );
    assert_eq!(
        dev.log[def + 3],
        GlCall::TexGeni {
            coord: GL_T,
            pname: GL_TEXTURE_GEN_MODE,
            param: GL_SPHERE_MAP
        }
    );
    assert_eq!(dev.log[def + 4], GlCall::Enable(GL_COLOR_MATERIAL));
    assert_eq!(
        dev.log[def + 5],
        GlCall::ColorMaterial {
            face: GL_FRONT_AND_BACK,
            mode: GL_AMBIENT_AND_DIFFUSE
        }
    );
    assert_eq!(dev.log[def + 6], GlCall::Enable(GL_SCISSOR_TEST));
    assert_eq!(dev.log[def + 7], GlCall::Enable(GL_POLYGON_OFFSET_FILL));
    // flush 派发段（影子首刷必触发：A 全零→B=~0→LIFO 派发 4,3,2,1,0）。
    let fl = def + 8;
    assert_eq!(dev.queue_capacity, 8); // FUN_6f0e4cc0: 5→8
    assert_eq!(dev.queue_count, 0);
    assert_eq!(
        dev.log[fl..fl + 4],
        [
            // idx3：GL_BLEND 值 0 → Disable。
            GlCall::Disable(GL_BLEND),
            // idx2：GL_AMBIENT 材质（devchain::GL_AMBIENT=0x1600）。
            GlCall::Materialfv {
                pname: war3::devchain::GL_AMBIENT,
                params: [0.0; 4]
            },
            // idx1：GL_AMBIENT_AND_DIFFUSE 材质。
            GlCall::Materialfv {
                pname: GL_AMBIENT_AND_DIFFUSE,
                params: [0.0; 4]
            },
            // idx0：polygonOffset 值 0 → Disable(0x8037)。
            GlCall::Disable(GL_POLYGON_OFFSET_FILL),
        ],
        "idx4=Noop 无记录；LIFO 序 4,3,2,1,0 中 4 空转"
    );
    // 尾标记（FUN_6f0f0a90 嫌疑体，体未开）。
    assert_eq!(
        dev.log[fl + 4],
        GlCall::SlotEvent(SlotEvent::InitialTailMarker)
    );
    assert_eq!(dev.log.len(), fl + 5);
    // 镜像域。
    assert_eq!(dev.field_520, 1);
    assert_eq!(dev.field_be0, 0);
    // 幂等：二次 flush 零派发。
    let before = dev.log.len();
    dev.flush_render_state();
    assert_eq!(dev.log.len(), before);
}

/// ③ 灯位置模型：方向型负向量归一化（w=0）/点型原向量（w=1）。
#[test]
fn light_position_models() {
    let directional = InitLightSource {
        enable_flag: 1,
        kind_flag: 0,
        pos: [3.0, 0.0, 4.0],
        diffuse_bytes: [0; 4],
        diffuse_intensity: 0.0,
        specular_bytes: [0; 4],
        specular_intensity: 0.0,
    };
    // {3,0,4} → 负向量 {−3,0,−4} 归一化（len 5，inv 0.2）→ {−0.6,0,−0.8,0}。
    assert_eq!(light_position(&directional), [-0.6, 0.0, -0.8, 0.0]);
    let point = InitLightSource {
        kind_flag: 1,
        pos: [1.0, 2.0, 3.0],
        ..directional
    };
    assert_eq!(light_position(&point), [1.0, 2.0, 3.0, 1.0]);
}

/// ④ 灯色彩投影与灯使能/点型分支（伪码逐值）。
#[test]
fn light_color_and_enable_branches() {
    // diffuse 字节内存序 [bc,bd,be,bf] → 参数 [be,bd,bc,bf]×intensity×1/255。
    let params = light_color_params(&[0x10, 0x20, 0x30, 0x40], 1.0);
    assert_eq!(
        params,
        [
            0x30 as f32 * BYTE_TO_F32,
            0x20 as f32 * BYTE_TO_F32,
            0x10 as f32 * BYTE_TO_F32,
            0x40 as f32 * BYTE_TO_F32
        ]
    );
    let mut dev = CGxDeviceOpenGL::new();
    let mut state = zero_state();
    state.lights[2] = InitLightSource {
        enable_flag: 7, // ≠0 → glEnable(GL_LIGHT2)
        kind_flag: 1,   // 点型
        pos: [2.0, 0.0, 0.0],
        diffuse_bytes: [0xff, 0, 0, 0x80],
        diffuse_intensity: 1.0,
        specular_bytes: [0; 4],
        specular_intensity: 0.5,
    };
    dev.apply_initial_state(&state);
    let base = 1 + 2 * 7;
    assert_eq!(dev.log[base + 2], GlCall::Enable(GL_LIGHT0 + 2));
    assert_eq!(
        dev.log[base + 1],
        GlCall::LightFv {
            light: GL_LIGHT0 + 2,
            pname: GL_POSITION,
            params: [2.0, 0.0, 0.0, 1.0]
        }
    );
    assert_eq!(
        dev.log[base + 3],
        GlCall::LightFv {
            light: GL_LIGHT0 + 2,
            pname: GL_DIFFUSE,
            params: light_color_params(&[0xff, 0, 0, 0x80], 1.0)
        }
    );
    assert_eq!(
        dev.log[base + 4],
        GlCall::LightFv {
            light: GL_LIGHT0 + 2,
            pname: GL_SPECULAR,
            params: light_color_params(&[0; 4], 0.5)
        }
    );
}

/// ⑤ 呈现态分支与深度函数数值（0x203/0x207 数值转录；gl.h 公开对照=
/// GL_LEQUAL/GL_ALWAYS——E-0022『0x207=GL_LESS』标签勘误候选，不作实现声明）。
#[test]
fn present_state_branches() {
    let mut dev = CGxDeviceOpenGL::new();
    let mut state = zero_state();
    state.present_states = PresentStates {
        lighting: true,
        fog: true,
        depth_compare: true,
        cull_face: true,
        draw_back: true,
    };
    state.depth_mask = 0xAA;
    dev.apply_initial_state(&state);
    let ps = 1 + 8 * 7 + 5;
    assert_eq!(dev.log[ps], GlCall::Enable(GL_LIGHTING));
    assert_eq!(dev.log[ps + 1], GlCall::Enable(GL_FOG));
    assert_eq!(dev.log[ps + 2], GlCall::DepthFunc(DEPTH_FUNC_STATE_ON));
    assert_eq!(dev.log[ps + 3], GlCall::DepthMask(true));
    assert_eq!(dev.log[ps + 4], GlCall::Enable(GL_CULL_FACE));
    assert_eq!(dev.log[ps + 5], GlCall::DrawBuffer(GL_BACK));
    assert_eq!(DEPTH_FUNC_STATE_ON, 0x203);
    assert_eq!(DEPTH_FUNC_STATE_OFF, 0x207);
}

/// ⑥ 设备层 flush 面独立行为（FUN_6f0e54f0 语义域；devchain 模型单一事实源）：
/// 影子首刷必触发/LIFO 序/值短路/派发后 B←A 幂等。
#[test]
fn device_flush_face() {
    let mut dev = CGxDeviceOpenGL::new();
    // A 栈预置值后 init：B=~A → 首刷必触发。
    for (i, slot) in dev.a_stack.iter_mut().enumerate() {
        slot.d0 = i as u32;
        slot.d1 = 0x100 + i as u32;
        slot.d2 = 0x200 + i as u32;
    }
    dev.dirty_queue_init();
    assert_eq!(dev.queue_count, 5);
    assert_eq!(dev.queue_capacity, 8);
    for i in 0..5 {
        assert_eq!(
            dev.b_stack[i],
            [!(i as u32), !(0x100 + i as u32), !(0x200 + i as u32)]
        );
    }
    // LIFO 派发：值全异 → 4,3,2,1,0 全派发；槽位记录=槽1 apply 语义。
    dev.flush_render_state();
    assert_eq!(dev.queue_count, 0);
    assert_eq!(dev.log.len(), 4); // idx4 Noop 无记录
    assert_eq!(dev.log[0], GlCall::Enable(GL_BLEND)); // idx3 d0=3≠0
                                                      // idx2/idx1 材质：d0 的 u32 字节投影 [d0>>16, d0>>8, d0, d0>>24]×1/255
                                                      // （与 render_device_e0106 material_params 同构）。
    assert_eq!(
        dev.log[1],
        GlCall::Materialfv {
            pname: war3::devchain::GL_AMBIENT,
            params: [0.0, 0.0, 2.0 * BYTE_TO_F32, 0.0], // idx2 d0=2
        }
    );
    assert_eq!(
        dev.log[2],
        GlCall::Materialfv {
            pname: GL_AMBIENT_AND_DIFFUSE,
            params: [0.0, 0.0, 1.0 * BYTE_TO_F32, 0.0], // idx1 d0=1
        }
    );
    assert_eq!(dev.log[3], GlCall::Disable(GL_POLYGON_OFFSET_FILL)); // idx0 d0=0 → 零分支
                                                                     // 幂等 + 值短路：只置脏不换值 → 零派发。
    dev.a_stack[1].dirty = true;
    dev.flush_render_state();
    assert_eq!(dev.log.len(), 4);
    // 换值+置脏 → 单槽派发，B←A。
    dev.a_stack[1].d0 = 0x55;
    dev.a_stack[1].dirty = true;
    let before = dev.log.len();
    dev.flush_render_state();
    assert_eq!(dev.log.len(), before + 1);
    assert_eq!(
        dev.b_stack[1],
        [0x55, 0x101, 0x201],
        "派发后 B←A（d0 换新，d1/d2 同步）"
    );
}

/// ⑦ 零向量方向光=NaN 位置参数（伪码逐值转录的忠实性锚：1/sqrt(0)=+inf、
/// −0×inf=NaN——原版体同式同结果；断言走 is_nan 不走 PartialEq）。
#[test]
fn zero_directional_light_yields_nan_position() {
    let mut dev = CGxDeviceOpenGL::new();
    let state = zero_state();
    dev.apply_initial_state(&state);
    let base = 1 + 7; // 灯 0 段
    let GlCall::LightFv { pname, params, .. } = dev.log[base + 1] else {
        panic!("位置记录缺失");
    };
    assert_eq!(pname, GL_POSITION);
    assert!(
        params.iter().all(|v| v.is_nan()),
        "零向量方向光→四参 NaN（伪码同式）"
    );
}
