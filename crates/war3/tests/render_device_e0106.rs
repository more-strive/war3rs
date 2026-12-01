//! E-0106 §⑪/E-0142/E-0174 消费检查：CGxDevice 接口形状+双后端形状层。
//!
//! 期望值取自 docs/evidence/e0106.md（§⑪基表三锚/OGL 45 槽）、e0142.md
//! （双后端身份/选择器）、e0174.md 摘要 `evidence/summaries/e0174-g1res.txt`
//! （1856ef87，三表对照全表）与 e0175.md E3（D3D 表尾落位），不从实现输出
//! 倒推。活档字节与编入常量不符 = 测试红，不做跳过。

mod common;

use std::path::Path;
use war3::devchain::{
    self, BackendKind, StateSlot, CGX_BASE_SLOT17_FRAME_SCHED, CGX_BASE_SLOT3_ASSEMBLE_PRE,
    GAMMA_APPLY_BODY, GAMMA_SECOND_BODY, GAMMA_SETTER, GL_VTABLE_VA, OGL_VTABLE_SLOTS, STATE_APPLY,
};
use war3::pe::PeImage;
use war3::render::device::d3d_shape::{
    CGxDeviceD3d, D3D_COL_VA, D3D_CTOR, D3D_TAIL_FORMAT_TABLE_OFF, D3D_TD_NAME, D3D_TD_VA,
    D3D_VTABLE_SLOTS, D3D_VTABLE_VA,
};
use war3::render::device::gl::{material_params, CGxDeviceOpenGL, GlCall, SlotEvent};
use war3::render::device::{
    backend_factory, backend_obj_size, backend_vtable_va, select_backend, slot_class, slot_offset,
    CGxDevice, SlotClass, BASE_PLACEHOLDER_SLOTS, BASE_PLACEHOLDER_VA, BASE_VTABLE_SLOTS,
    GL_INHERIT_BASE_SLOTS, SHARED_SLOTS, SLOT_ASSEMBLE, SLOT_CLEAR, SLOT_FRAME, SLOT_GAMMA,
    SLOT_MODE_RESWITCH, SLOT_RENDER_STATE_APPLY, SLOT_SUBMIT_BAND_BEGIN, SLOT_SUBMIT_BAND_END,
    SLOT_TEX_BIND_AUX, SLOT_TEX_SUBMIT_BEGIN, SLOT_TEX_SUBMIT_CORE, SLOT_TEX_SUBMIT_END,
    SLOT_TEX_UPLOAD,
};

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn load() -> Vec<u8> {
    let path = Path::new(GAME_DLL);
    assert!(path.exists(), "缺基准目标 Game.dll");
    let data = std::fs::read(path).expect("Game.dll 读取失败");
    assert_eq!(
        hex(&common::sha256(&data)),
        GAME_DLL_SHA256,
        "Game.dll 哈希与登记不符"
    );
    data
}

/// ① 后端选择器契约（E-0142 事实B 形状级；与 devchain 同源转发）。
#[test]
fn backend_selector_contract() {
    // 默认 D3D；-opengl 或 "Gfx OpenGL"≠0 → GL；-d3d 强制回置。
    assert_eq!(select_backend(false, false, 0), BackendKind::D3d);
    assert_eq!(select_backend(true, false, 0), BackendKind::OpenGL);
    assert_eq!(select_backend(false, false, 1), BackendKind::OpenGL);
    assert_eq!(select_backend(true, true, 1), BackendKind::D3d);
    assert_eq!(select_backend(false, true, 0), BackendKind::D3d);
    // 与 devchain 同源（单一事实源转发，非复制）。
    for opengl in [false, true] {
        for d3d in [false, true] {
            for reg in [0u32, 1, 0xffff] {
                assert_eq!(
                    select_backend(opengl, d3d, reg),
                    devchain::backend_select(opengl, d3d, reg)
                );
            }
        }
    }
    // 后端身份（E-0142 断言串分配器实参）。
    assert_eq!(
        backend_factory(BackendKind::OpenGL),
        devchain::FN_GL_FACTORY
    );
    assert_eq!(backend_factory(BackendKind::D3d), devchain::FN_D3D_FACTORY);
    assert_eq!(backend_obj_size(BackendKind::OpenGL), 0xbfc);
    assert_eq!(backend_obj_size(BackendKind::D3d), 0x1ef8);
    assert_eq!(backend_vtable_va(BackendKind::OpenGL), GL_VTABLE_VA);
    assert_eq!(backend_vtable_va(BackendKind::D3d), D3D_VTABLE_VA);
}

/// ② 三表 45 槽锚与分类（E-0106 §⑪ + E-0174 对照表）。
#[test]
fn slot_tables_anchors_and_classification() {
    // 槽位锚常量。
    assert_eq!(SLOT_TEX_UPLOAD, 0);
    assert_eq!(SLOT_RENDER_STATE_APPLY, 1);
    assert_eq!(SLOT_ASSEMBLE, 3);
    assert_eq!(SLOT_MODE_RESWITCH, 5);
    assert_eq!(SLOT_GAMMA, 7);
    assert_eq!(SLOT_CLEAR, 15);
    assert_eq!(SLOT_FRAME, 17);
    assert_eq!(slot_offset(7), 0x1c);
    assert_eq!(slot_offset(15), 0x3c);
    // 基表三锚（E-0106 §⑪）。
    assert_eq!(BASE_VTABLE_SLOTS[3], CGX_BASE_SLOT3_ASSEMBLE_PRE);
    assert_eq!(BASE_VTABLE_SLOTS[7], GAMMA_SETTER);
    assert_eq!(BASE_VTABLE_SLOTS[17], CGX_BASE_SLOT17_FRAME_SCHED);
    // OGL 锚位（与 devchain 全量同源交叉）。
    assert_eq!(OGL_VTABLE_SLOTS[0], devchain::FN_GL_TEX_UPLOAD);
    assert_eq!(OGL_VTABLE_SLOTS[1], STATE_APPLY);
    assert_eq!(OGL_VTABLE_SLOTS[3], devchain::FN_ASSEMBLE_BODY);
    assert_eq!(OGL_VTABLE_SLOTS[5], devchain::FN_MODE_RETRY);
    assert_eq!(OGL_VTABLE_SLOTS[7], GAMMA_APPLY_BODY);
    assert_eq!(OGL_VTABLE_SLOTS[17], 0x6f0f_0cc0);
    // D3D 锚位（E-0174）。
    assert_eq!(D3D_VTABLE_SLOTS[3], 0x6f0e_bf70);
    assert_eq!(D3D_VTABLE_SLOTS[5], 0x6f0e_c050);
    assert_eq!(D3D_VTABLE_SLOTS[7], GAMMA_SECOND_BODY);
    assert_eq!(D3D_VTABLE_SLOTS[14], 0x6f0e_cb40);
    assert_eq!(D3D_VTABLE_SLOTS[15], 0x6f0e_66f0);
    assert_eq!(D3D_VTABLE_SLOTS[17], 0x6f0e_d080);
    // 分类：共享 12（三表同值）。
    assert_eq!(SHARED_SLOTS.len(), 12);
    for &s in &SHARED_SLOTS {
        assert_eq!(slot_class(s), SlotClass::SharedDefault);
        assert_eq!(BASE_VTABLE_SLOTS[s], OGL_VTABLE_SLOTS[s]);
        assert_eq!(BASE_VTABLE_SLOTS[s], D3D_VTABLE_SLOTS[s]);
    }
    // GL 沿用基表 3 槽。
    assert_eq!(GL_INHERIT_BASE_SLOTS, [39, 40, 41]);
    for &s in &GL_INHERIT_BASE_SLOTS {
        assert_eq!(slot_class(s), SlotClass::GlInheritsBase);
        assert_eq!(OGL_VTABLE_SLOTS[s], BASE_VTABLE_SLOTS[s]);
        assert_ne!(D3D_VTABLE_SLOTS[s], BASE_VTABLE_SLOTS[s]);
    }
    // 基表占位桩 6 槽（0x6f771134）。
    assert_eq!(BASE_PLACEHOLDER_SLOTS, [1, 9, 12, 13, 14, 44]);
    for &s in &BASE_PLACEHOLDER_SLOTS {
        assert_eq!(BASE_VTABLE_SLOTS[s], BASE_PLACEHOLDER_VA);
        assert_ne!(OGL_VTABLE_SLOTS[s], BASE_PLACEHOLDER_VA);
        assert_ne!(D3D_VTABLE_SLOTS[s], BASE_PLACEHOLDER_VA);
    }
    // 相异槽计数 33/45（E-0174「共享 12/45，相异 33/45」）。
    let diverged = (0..45)
        .filter(|&s| OGL_VTABLE_SLOTS[s] != D3D_VTABLE_SLOTS[s])
        .count();
    assert_eq!(diverged, 33);
}

/// ③ 槽1 apply 语义（GL 侧 FUN_6f0ea310 switch 转录；值源=A 栈 d0）。
#[test]
fn ogl_slot1_render_state_apply() {
    let mut dev = CGxDeviceOpenGL::new();
    assert_eq!(dev.kind(), BackendKind::OpenGL);
    // case 0：非零 f32 → PolygonOffset(f×−16.0)+Enable(0x8037)。
    dev.a_stack[0] = slot(0, f32::to_bits(2.0));
    dev.render_state_apply(0);
    assert_eq!(
        dev.log,
        vec![
            GlCall::PolygonOffset {
                slope_scaled: 2.0 * -16.0
            },
            GlCall::Enable(devchain::GL_POLYGON_OFFSET_FILL),
        ]
    );
    // case 0：零 → Disable(0x8037)。
    let mut dev = CGxDeviceOpenGL::new();
    dev.a_stack[0] = slot(0, 0);
    dev.render_state_apply(0);
    assert_eq!(
        dev.log,
        vec![GlCall::Disable(devchain::GL_POLYGON_OFFSET_FILL)]
    );
    // case 1：GL_AMBIENT_AND_DIFFUSE；字节投影 (v>>16,v>>8,v,v>>24)×(1/255)。
    // 期望值用乘法常量（原版体 ×0.003921569=f32(1/255)，非除法——尾数一位差）。
    const SCALE: f32 = 1.0 / 255.0;
    let mut dev = CGxDeviceOpenGL::new();
    dev.a_stack[1] = slot(1, 0x1122_3344);
    dev.render_state_apply(1);
    let expected_params = material_params(0x1122_3344);
    assert_eq!(
        expected_params,
        [
            0x22 as f32 * SCALE,
            0x33 as f32 * SCALE,
            0x44 as f32 * SCALE,
            0x11 as f32 * SCALE
        ]
    );
    assert_eq!(
        dev.log,
        vec![GlCall::Materialfv {
            pname: devchain::GL_AMBIENT_AND_DIFFUSE,
            params: expected_params,
        }]
    );
    // case 2：GL_AMBIENT。
    let mut dev = CGxDeviceOpenGL::new();
    dev.a_stack[2] = slot(2, 0x0000_00ff);
    dev.render_state_apply(2);
    assert_eq!(
        dev.log,
        vec![GlCall::Materialfv {
            pname: devchain::GL_AMBIENT,
            params: [0.0, 0.0, 255.0f32 * SCALE, 0.0],
        }]
    );
    // case 3：GL_BLEND 开关。
    let mut dev = CGxDeviceOpenGL::new();
    dev.a_stack[3] = slot(3, 1);
    dev.render_state_apply(3);
    assert_eq!(dev.log, vec![GlCall::Enable(devchain::GL_BLEND)]);
    let mut dev = CGxDeviceOpenGL::new();
    dev.a_stack[3] = slot(3, 0);
    dev.render_state_apply(3);
    assert_eq!(dev.log, vec![GlCall::Disable(devchain::GL_BLEND)]);
    // case 4（Noop）与 idx≥5（无登记态）：零记录。
    let mut dev = CGxDeviceOpenGL::new();
    dev.a_stack[4] = slot(4, 0xdead_beef);
    dev.render_state_apply(4);
    dev.render_state_apply(5);
    dev.render_state_apply(99);
    assert!(dev.log.is_empty());
}

fn slot(_idx: usize, d0: u32) -> StateSlot {
    StateSlot {
        d0,
        d1: 0,
        d2: 0,
        dirty: true,
    }
}

/// ④ 形状级事件面：槽位标记/清屏色实参/D3D 收口面。
/// （槽7 gamma 自刀③起落真实模型——激活门默认关=零记录，语义断言归
/// render_device_e0175；此处只验证门关路径不冒充记录。）
#[test]
fn shape_level_events() {
    let mut dev = CGxDeviceOpenGL::new();
    dev.tex_upload();
    dev.assemble();
    dev.mode_reswitch();
    // 槽7：默认容器未激活（this+0x9c 镜像 false）→激活门跳过=零新增记录
    // （E-0175 E4 门语义；真实应用面见 render_device_e0175）。
    dev.gamma_apply(0.7, false);
    assert_eq!(dev.log.len(), 3);
    dev.frame();
    dev.clear(0xff00_0000);
    assert_eq!(
        dev.log,
        vec![
            GlCall::SlotEvent(SlotEvent::TexUpload),
            GlCall::SlotEvent(SlotEvent::Assemble),
            GlCall::SlotEvent(SlotEvent::ModeReswitch),
            GlCall::SlotEvent(SlotEvent::Frame),
            GlCall::ClearColor(0xff00_0000),
        ]
    );
    // D3D 收口面：形状级标记（D3D9 本体不实现）；槽7 默认=能力位/激活位
    // 双关（运行期 D3D 填写位在模型中缺省 false）→零记录。
    let mut d3d = CGxDeviceD3d::new();
    assert_eq!(d3d.kind(), BackendKind::D3d);
    assert_eq!(d3d.slots, D3D_VTABLE_SLOTS);
    d3d.render_state_apply(1);
    d3d.gamma_apply(0.7, false);
    d3d.clear(0xff00_0000);
    assert_eq!(
        d3d.log,
        vec![
            war3::render::device::D3dEvent::SlotClosure(SLOT_RENDER_STATE_APPLY),
            war3::render::device::D3dEvent::ClearColor(0xff00_0000),
        ]
    );
}

/// ⑤ 活档字节锚：三表 45 槽逐值 + D3D 表尾邻接 + TD 名串 + 基表占位桩
/// （E-0174 摘要双源等值断言复演；语料缺失=红）。
#[test]
fn live_vtable_cross_check() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");

    let read_slots = |image: &PeImage<'_>, va: u32| -> Option<[u32; 45]> {
        let base = image.va_to_rva(va)?;
        let mut out = [0u32; 45];
        for (i, slot) in out.iter_mut().enumerate() {
            *slot = image.read_u32(base + (i * 4) as u32)?;
        }
        Some(out)
    };

    // 基表 0x6f95d738 活档 == 编入 BASE_VTABLE_SLOTS。
    let base_live = read_slots(&image, devchain::CGX_BASE_VTABLE_VA).expect("基表 VA 不在映射内");
    assert_eq!(base_live, BASE_VTABLE_SLOTS);
    // OGL 表 0x6f95d960 活档 == devchain::OGL_VTABLE_SLOTS。
    let ogl_live = read_slots(&image, GL_VTABLE_VA).expect("OGL 表 VA 不在映射内");
    assert_eq!(ogl_live, OGL_VTABLE_SLOTS);
    // D3D 表 0x6f95d87c 活档 == 编入 D3D_VTABLE_SLOTS。
    let d3d_live = read_slots(&image, D3D_VTABLE_VA).expect("D3D 表 VA 不在映射内");
    assert_eq!(d3d_live, D3D_VTABLE_SLOTS);
    // D3D 表尾 +0xb4 = 格式表首项 0x16（E-0175 E3 落位定案）。
    let tail_rva = image
        .va_to_rva(D3D_VTABLE_VA)
        .expect("D3D 表 VA 不在映射内")
        + D3D_TAIL_FORMAT_TABLE_OFF as u32;
    assert_eq!(image.read_u32(tail_rva), Some(0x16));
    // 基表占位桩活档（6 槽逐槽）。
    for &s in &BASE_PLACEHOLDER_SLOTS {
        let rva = image
            .va_to_rva(devchain::CGX_BASE_VTABLE_VA)
            .expect("基表 VA 不在映射内");
        assert_eq!(
            image.read_u32(rva + slot_offset(s)),
            Some(BASE_PLACEHOLDER_VA),
            "占位桩槽 {s} 活档不符"
        );
    }
    // TD 名串（TD+8 名串域，COL→TD 链字节锚）。
    let base_rva = image
        .va_to_rva(devchain::CGX_BASE_TD_VA + 8)
        .expect("基表 TD 名串 VA 不在映射内");
    assert_eq!(image.cstr(base_rva, 64), Some(devchain::CGX_BASE_TD_NAME));
    let d3d_rva = image
        .va_to_rva(D3D_TD_VA + 8)
        .expect("D3D TD 名串 VA 不在映射内");
    assert_eq!(image.cstr(d3d_rva, 64), Some(D3D_TD_NAME));
    // COL VA 在映射内（表头−4 链形状）。
    assert!(image.va_to_rva(D3D_COL_VA).is_some());
    assert_eq!(D3D_CTOR, devchain::FN_D3D_CTOR);
}

// ── 提交带包装族（E-0234 g..j 事实A 消费——2026-11-15 提交带消费刀） ──

/// 三表槽 26-30/38 活档值==编入表（E-0174 三表×E-0234 包装族虚调槽对合：
/// 包装体尾跳落点=当前设备表对应槽）。
#[test]
fn submit_band_slots_alive_anchor() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    let base_rva = image
        .va_to_rva(devchain::CGX_BASE_VTABLE_VA)
        .expect("基表 VA 不在映射内");
    let ogl_rva = image.va_to_rva(GL_VTABLE_VA).expect("GL 表 VA 不在映射内");
    let d3d_rva = image
        .va_to_rva(D3D_VTABLE_VA)
        .expect("D3D 表 VA 不在映射内");
    for s in [
        SLOT_SUBMIT_BAND_BEGIN,
        SLOT_TEX_SUBMIT_BEGIN,
        SLOT_TEX_SUBMIT_CORE,
        SLOT_TEX_SUBMIT_END,
        SLOT_SUBMIT_BAND_END,
        SLOT_TEX_BIND_AUX,
    ] {
        assert_eq!(
            image.read_u32(base_rva + slot_offset(s)),
            Some(BASE_VTABLE_SLOTS[s]),
            "基表槽 {s} 活档不符"
        );
        assert_eq!(
            image.read_u32(ogl_rva + slot_offset(s)),
            Some(OGL_VTABLE_SLOTS[s]),
            "GL 表槽 {s} 活档不符"
        );
        assert_eq!(
            image.read_u32(d3d_rva + slot_offset(s)),
            Some(D3D_VTABLE_SLOTS[s]),
            "D3D 表槽 {s} 活档不符"
        );
    }
    // 槽 38 三表同值（SHARED_SLOTS 成员——提交带槽与既有分类自洽）。
    assert!(SHARED_SLOTS.contains(&SLOT_TEX_BIND_AUX));
    assert_eq!(slot_class(SLOT_TEX_BIND_AUX), SlotClass::SharedDefault);
    assert_eq!(
        slot_class(SLOT_SUBMIT_BAND_BEGIN),
        SlotClass::DerivedSpecialized,
        "槽 26-30 双后端各自特化"
    );
}

/// 包装族表形状：六行 VA/槽/计数器配对（E-0234 g/j raw 逐体；双计数器
/// 543c/5440 区间对配 ++/−−；3540/34b0 纯尾跳无计数）+查询面+编排/八连体
/// 常量锚。
#[test]
fn submit_band_wrapper_model() {
    use war3::render::device::{
        submit_band_wrapper, submit_band_wrapper as sbw, SubmitBandWrapper,
        RENDER_STATE_OCTET_E0234, RENDER_STATE_UNIT_E0234, SUBMIT_BAND_WRAPPERS_E0234,
        TEX_SUBMIT_RELAY_E0234,
    };
    // 区间对 543c：进++/出--。
    let begin = sbw(0x6f0e_35b0).expect("35b0 在表");
    let end = sbw(0x6f0e_3670).expect("3670 在表");
    assert_eq!(
        (begin.counter, end.counter),
        (Some((0x6fbc_543c, 1)), Some((0x6fbc_543c, -1))),
        "提交区间计数器配对"
    );
    assert_eq!(begin.slot, SLOT_SUBMIT_BAND_BEGIN);
    assert_eq!(end.slot, SLOT_SUBMIT_BAND_END);
    // 纹理提交对 5440。
    let tb = sbw(0x6f0e_3550).expect("3550 在表");
    let te = sbw(0x6f0e_3640).expect("3640 在表");
    assert_eq!(
        (tb.counter, te.counter),
        (Some((0x6fbc_5440, 1)), Some((0x6fbc_5440, -1)))
    );
    // 纯尾跳两体无计数。
    for va in [0x6f0e_3540u32, 0x6f0e_34b0] {
        assert_eq!(sbw(va).expect("在表").counter, None, "{va:#x} 纯尾跳");
    }
    // 槽互异（六包装→五槽：27/28/29 各一+26/30+38）。
    let slots: std::collections::HashSet<usize> =
        SUBMIT_BAND_WRAPPERS_E0234.iter().map(|w| w.slot).collect();
    assert_eq!(slots.len(), 6, "六包装六槽一一对应");
    // 非 包装 VA 查询 None。
    assert_eq!(submit_band_wrapper(0x6f0e_3520), None, "3520=编排体非包装");
    assert_eq!(TEX_SUBMIT_RELAY_E0234, 0x6f0e_3520);
    assert_eq!(RENDER_STATE_OCTET_E0234, 0x6f0e_1380);
    assert_eq!(RENDER_STATE_UNIT_E0234, 0x6f0e_11d0);
    let _: SubmitBandWrapper = begin; // 行类型 Copy 形状锚。
}

// ── 提交带实现面（E-0234 k..l 消费——2026-11-15 绘制站刀） ──

/// 图元计数公式真值表+三表活档对合（零桥钉值：DIV/SUB/MODE @
/// 0x6fb665e8/0x6fb66600/0x6fb66d8c）。
#[test]
fn prim_count_tables_and_formula() {
    use war3::render::device::{
        prim_count_e0234, PrimKind, PRIM_DEGENERATE_SUB_E0234, PRIM_GL_MODE_E0234,
        PRIM_VERTS_PER_E0234,
    };
    assert_eq!(PRIM_VERTS_PER_E0234, [1, 2, 1, 3, 1, 1]);
    assert_eq!(PRIM_DEGENERATE_SUB_E0234, [0, 0, 1, 0, 2, 2]);
    assert_eq!(PRIM_GL_MODE_E0234, [0, 1, 3, 4, 5, 6]);
    // 公式：TRIANGLES=÷3；STRIP/FAN=−2；LINE_STRIP=−1；LINES=÷2；POINTS=恒等。
    assert_eq!(prim_count_e0234(9, PrimKind::Triangles), 3);
    assert_eq!(prim_count_e0234(10, PrimKind::Triangles), 3, "整除截断");
    assert_eq!(prim_count_e0234(7, PrimKind::TriangleStrip), 5);
    assert_eq!(prim_count_e0234(7, PrimKind::TriangleFan), 5);
    assert_eq!(prim_count_e0234(5, PrimKind::LineStrip), 4);
    assert_eq!(prim_count_e0234(6, PrimKind::Lines), 3);
    assert_eq!(prim_count_e0234(4, PrimKind::Points), 4);
    // 活档三表（哈希门内逐值==编入常量）。
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    let tables: [(u32, &[i32]); 3] = [
        (0x6fb6_65e8, &PRIM_VERTS_PER_E0234.map(|v| v as i32)),
        (0x6fb6_6600, &PRIM_DEGENERATE_SUB_E0234),
        (0x6fb6_6d8c, &PRIM_GL_MODE_E0234.map(|v| v as i32)),
    ];
    for (va, want) in tables {
        let rva = image.va_to_rva(va).expect("表 VA 在映射内");
        for i in 0..want.len() {
            let got = image.read_u32(rva + (i * 4) as u32).expect("表项可读") as i32;
            assert_eq!(got, want[i], "表 {va:#x}[{i}] 活档不符");
        }
    }
    // 越界垫位（型 6 处 mode=0——k..l 零桥读形）。
    let rva = image.va_to_rva(0x6fb6_6d8c).unwrap();
    assert_eq!(image.read_u32(rva + 24).unwrap(), 0, "型 6 越界垫 0");
}

/// GL/D3D 绘制站+基类统计域（k..l 事实1-3：暂存三元组/glDrawElements 实参
/// 面+条件 glFinish 门/D3D vt+0x148 形状与 0x584 字段对合注记）。
#[test]
fn draw_station_models() {
    use war3::render::device::{
        d3d_draw_indexed_primitive_e0234, gl_draw_elements_e0234, GlDrawCallE0234,
        PredrawChainE0234, SubmitBandStats, GL_UNSIGNED_SHORT_E0234,
    };
    // GL：型 4（STRIP）→mode 5；索引型恒 0x1403；glFinish 门=[0x504]&0x20==0。
    let g = gl_draw_elements_e0234(4, 96, 0x1234_5678, false).expect("域内");
    assert_eq!(
        g,
        GlDrawCallE0234 {
            mode: 5,
            count: 96,
            index_type: GL_UNSIGNED_SHORT_E0234,
            indices: 0x1234_5678,
            finish_gate_open: true,
        }
    );
    assert_eq!(GL_UNSIGNED_SHORT_E0234, 0x1403);
    let g2 = gl_draw_elements_e0234(0, 1, 2, true).expect("域内");
    assert!(!g2.finish_gate_open, "位 0x20 置→不调 glFinish");
    assert!(
        gl_draw_elements_e0234(6, 1, 2, false).is_none(),
        "型 6 越界不猜"
    );
    // D3D：vt+0x148 恒定+0x714/0x718 镜像。
    let d = d3d_draw_indexed_primitive_e0234(0xdead_beef, 3, 42);
    assert_eq!(d.device_584, 0xdead_beef);
    assert_eq!(d.vt_off, 0x148);
    assert_eq!((d.kind_mirror_714, d.count_mirror_718), (3, 42));
    // 基类统计域：26 累计+27 暂存+28 图元累计/调用计数（TRIANGLES 9→3）。
    let mut s = SubmitBandStats::default();
    s.band_begin_05c(1);
    s.tex_submit_stage_074_078(3, 9);
    assert_eq!(s.tex_submit_core_060_064(), Some(3));
    s.band_begin_05c(1);
    s.tex_submit_stage_074_078(4, 7); // STRIP 7→5
    assert_eq!(s.tex_submit_core_060_064(), Some(5));
    assert_eq!(
        (s.draw_acc_05c, s.prims_acc_060, s.calls_064),
        (2, 8, 2),
        "统计域累计（k..l 事实1 字段对合）"
    );
    // 越界暂存=不猜。
    s.tex_submit_stage_074_078(6, 9);
    assert_eq!(s.tex_submit_core_060_064(), None);
    assert_eq!(s.calls_064, 2, "越界不计数");
    // predraw 链同构：尾步共享 54f0。
    assert_eq!(PredrawChainE0234::GL[4], 0x6f0e_54f0);
    assert_eq!(PredrawChainE0234::D3D[4], 0x6f0e_54f0);
    assert_eq!(PredrawChainE0234::GL.len(), 5);
}

// ── 渲染态真身面（E-0234 m 消费——2026-11-15 渲染态刀） ──

/// 混合模式表对活档锚+六档语义+域外拒绝（m 事实3）。
#[test]
fn blend_tables_and_pair_domain() {
    use war3::render::device::{blend_pair_e0234, BLEND_DST_E0234, BLEND_SRC_E0234};
    assert_eq!(
        BLEND_SRC_E0234,
        [0x1, 0x302, 0x302, 0x302, 0x306, 0x306],
        "SRC 表=零桥钉值"
    );
    assert_eq!(
        BLEND_DST_E0234,
        [0x0, 0x303, 0x303, 0x1, 0x0, 0x300],
        "DST 表=零桥钉值"
    );
    // 活档对合（哈希门内逐值）。
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    for (va, want) in [
        (0x6fb6_6c30, &BLEND_SRC_E0234),
        (0x6fb6_6c48, &BLEND_DST_E0234),
    ] {
        let rva = image.va_to_rva(va).expect("表 VA 在映射内");
        for i in 0..want.len() {
            assert_eq!(
                image.read_u32(rva + (i * 4) as u32).expect("可读"),
                want[i],
                "混合表 {va:#x}[{i}] 活档不符"
            );
        }
    }
    // 六档语义：0=不透明/1·2=标准 α/3=加色/4=乘色/5=(DST_COLOR,SRC_COLOR)。
    assert_eq!(blend_pair_e0234(0), Ok((0x1, 0x0)));
    assert_eq!(blend_pair_e0234(1), Ok((0x302, 0x303)));
    assert_eq!(blend_pair_e0234(2), Ok((0x302, 0x303)));
    assert_eq!(blend_pair_e0234(3), Ok((0x302, 0x1)));
    assert_eq!(
        blend_pair_e0234(4),
        Ok((0x306, 0x0)),
        "乘色档（阴影调制面）"
    );
    assert_eq!(blend_pair_e0234(5), Ok((0x306, 0x300)));
    // 域外（表值 0x2601/0x800=垫）不猜。
    assert_eq!(blend_pair_e0234(6), Err(6));
    assert_eq!(blend_pair_e0234(7), Err(7));
}

/// 纹理单元 env 三态+裁剪并集+脏机制（m 事实2/4/5/6）。
#[test]
fn render_state_truths() {
    use war3::render::device::{
        clip_union_e0234, tex_unit_env_e0234, ClipRectE0234, RenderStateDirtyE0234, TexUnitEnvE0234,
    };
    // 单元 env：0=禁用/1=MODULATE/其余=DECAL。
    assert_eq!(tex_unit_env_e0234(0), TexUnitEnvE0234::Disabled);
    assert_eq!(tex_unit_env_e0234(1), TexUnitEnvE0234::Modulate);
    assert_eq!(tex_unit_env_e0234(2), TexUnitEnvE0234::Decal);
    assert_eq!(tex_unit_env_e0234(u32::MAX), TexUnitEnvE0234::Decal);
    // 裁剪并集：交集钳位合并。
    let full = ClipRectE0234 {
        active: false,
        min_x: 0,
        min_y: 0,
        max_x: 800,
        max_y: 600,
        full_w: 800,
        full_h: 600,
    };
    let merged = clip_union_e0234(&full, (10, 20, 110, 220));
    assert_eq!(
        (
            merged.active,
            merged.min_x,
            merged.min_y,
            merged.max_x,
            merged.max_y
        ),
        (true, 10, 20, 110, 220),
        "首次并入=源矩形（并集在空域上）"
    );
    // 二次并入：钳位收缩。
    let merged2 = clip_union_e0234(&merged, (50, 30, 300, 200));
    assert_eq!(
        (merged2.min_x, merged2.min_y, merged2.max_x, merged2.max_y),
        (50, 30, 110, 200),
        "交集四向钳位"
    );
    // 空源（x>=x2）：复位全视口。
    let reset = clip_union_e0234(&merged2, (100, 100, 100, 400));
    assert_eq!(
        (reset.min_x, reset.min_y, reset.max_x, reset.max_y),
        (0, 0, 800, 600),
        "空交集=复位全视口"
    );
    // 脏机制：stage 置脏（对影子比对——未 flush 前同值重暂存仍脏）；
    // flush 差异行 apply+影子更新；flush 后同值重暂存不脏、再 flush 空转。
    let mut d = RenderStateDirtyE0234::default();
    assert!(d.stage(3, 0x11), "新行=脏");
    assert!(d.stage(3, 0x11), "影子未更新前恒脏（5840 对影比对）");
    assert!(d.stage(7, 0x22));
    let mut applied = Vec::new();
    let got = d.flush(|i| applied.push(i));
    assert_eq!(got, vec![7, 3], "逆序遍历（54f0 形）");
    assert_eq!(applied, vec![7, 3], "槽1 apply 回调按序");
    // 影子已更新：同值重暂存不脏、flush 空转。
    assert!(!d.stage(3, 0x11));
    assert!(!d.stage(7, 0x22));
    assert!(d.flush(|_| unreachable!("无差异不回调")).is_empty());
    // 值变更后再 flush：单行差异。
    assert!(d.stage(7, 0x33));
    let got2 = d.flush(|_| {});
    assert_eq!(got2, vec![7]);
}

// ── 渲染带终批（E-0234 n 消费——设备真值六表族收编） ──

/// alpha ref 表活档锚+取值/alpha 测试实参+终批 VA 锚。
#[test]
fn alpha_ref_table_and_final_anchors() {
    use war3::render::device::{
        alpha_ref_e0234, alpha_test_ref_e0234, ALPHA_REF_E0234, D3D_STAGE_SETTER_E0234,
        D3D_STAGE_SETTER_VT_OFF_E0234, GFX_NOFOG_GATE_E0234,
    };
    assert_eq!(ALPHA_REF_E0234, [255, 192, 4, 4, 4, 4], "六档钉值");
    // 活档对合。
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    let rva = image.va_to_rva(0x6fb6_6618).expect("表 VA 在映射内");
    for i in 0..6 {
        assert_eq!(
            image.read_u32(rva + (i * 4) as u32).expect("可读"),
            ALPHA_REF_E0234[i],
            "alpha 表 [{i}] 活档不符"
        );
    }
    // 取值+alpha 测试实参（×1/255）。
    assert_eq!(alpha_ref_e0234(0), Ok(255));
    assert_eq!(alpha_ref_e0234(1), Ok(192));
    assert_eq!(alpha_ref_e0234(2), Ok(4), "档 2 起=4（实读字节为准）");
    assert_eq!(alpha_ref_e0234(5), Ok(4));
    assert_eq!(alpha_ref_e0234(6), Err(6), "域外不猜");
    assert_eq!(alpha_test_ref_e0234(0), Ok(1.0), "255×1/255=1.0");
    assert_eq!(alpha_test_ref_e0234(1), Ok(192.0 * 0.003_921_569));
    assert_eq!(alpha_test_ref_e0234(2), Ok(4.0 * 0.003_921_569));
    // 终批 VA 锚（NoFog 门=D3D 雾域；级 setter vt+0x104）。
    assert_eq!(GFX_NOFOG_GATE_E0234, 0x6f0e_efd0);
    assert_eq!(D3D_STAGE_SETTER_E0234, 0x6f0e_f460);
    assert_eq!(D3D_STAGE_SETTER_VT_OFF_E0234, 0x104);
}

// ── 提交带审计面（E-0234 提交带班消费——DrawList→原版提交记账派生） ──

/// 审计派生真值：三 quad 两纹理（A,A,B）→段 {A×2,B×1}；统计域
/// （绘制 1/图元 6/调用 2）与发射形状（mode=4/索引数×6/0x1403/门两态）。
#[test]
fn submit_audit_from_draw_list() {
    use war3::render::device::PrimKind;
    use war3::render::frameui::{submit_audit_e0234, DrawList, DrawQuad, MAX_QUADS_PER_BATCH};
    let mk = |texture: u32| DrawQuad {
        dst: [0.0, 0.0, 1.0, 1.0],
        uv: [0.0, 0.0, 1.0, 0.0],
        uv_corners: None,
        texture,
        color: [1.0; 4],
        frame_alpha: 1.0,
        z: None,
    };
    let mut list = DrawList::default();
    list.quads = vec![mk(0), mk(0), mk(1)]; // 段：tex0×2 + tex1×1
    let a = submit_audit_e0234(&list, false);
    assert_eq!(a.stats.draw_acc_05c, 1, "帧一次提交区间");
    assert_eq!(a.stats.calls_064, 2, "两纹理段=两次纹理提交");
    assert_eq!(
        a.stats.prims_acc_060, 6,
        "图元=（2+1）quad×2 三角=6（六索引模板/3）"
    );
    assert_eq!(a.runs.len(), 2);
    assert_eq!(
        (
            a.runs[0].texture,
            a.runs[0].mode,
            a.runs[0].index_count,
            a.runs[0].index_type
        ),
        (0, 4, 12, 0x1403),
        "GL_TRIANGLES+段×6+u16"
    );
    assert_eq!((a.runs[1].texture, a.runs[1].index_count), (1, 6));
    assert!(a.runs[0].finish_gate_open, "flag 关=glFinish 门开");
    let b = submit_audit_e0234(&list, true);
    assert!(!b.runs[0].finish_gate_open, "0x504 位 0x20 置=门关");
    // 空列表=零段零提交（区间进仍计 1——原版帧提交恒开区间）。
    let empty = submit_audit_e0234(&DrawList::default(), false);
    assert!(empty.runs.is_empty());
    assert_eq!((empty.stats.draw_acc_05c, empty.stats.calls_064), (1, 0));
    // 索引域上限切段（MAX_QUADS_PER_BATCH=16384）：同纹理超限分两段。
    let mut big = DrawList::default();
    big.quads = vec![mk(0); MAX_QUADS_PER_BATCH + 1];
    let c = submit_audit_e0234(&big, false);
    assert_eq!(c.runs.len(), 2, "u16 顶点域上限切段");
    assert_eq!(c.runs[0].index_count, MAX_QUADS_PER_BATCH as u32 * 6);
    let _ = PrimKind::Triangles; // 域枚举引用锚
}

// ── GL 状态域深读（E-0234 m raw 深读消费——雾全参数+深度位解码） ──

/// 雾模式表活档+域门+逐字段脏检查发射序。
#[test]
fn fog_domain_deep_read() {
    use war3::render::device::{
        fog_calls_e0234, fog_mode_e0234, FogCallE0234, FogParamsE0234, FOG_MODE_E0234,
    };
    assert_eq!(FOG_MODE_E0234, [0x2601, 0x800, 0x801], "LINEAR/EXP/EXP2");
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    let rva = image.va_to_rva(0x6fb6_6c60).expect("表 VA 在映射内");
    for i in 0..3 {
        assert_eq!(
            image.read_u32(rva + (i * 4) as u32).unwrap(),
            FOG_MODE_E0234[i]
        );
    }
    assert_eq!(fog_mode_e0234(0), Ok(0x2601));
    assert_eq!(fog_mode_e0234(2), Ok(0x801));
    assert_eq!(fog_mode_e0234(3), Err(3), "域外（邻表渗入）不猜");
    // 逐字段脏检查：全同=零发射；单字段变=单发射（序=mode→start→end→
    // density→color——eac20 体序；字段名按 glFogf pname 勘正＝E-0304 增补四）。
    let sh = FogParamsE0234 {
        mode: 0,
        start: 0.1,
        end: 100.0,
        density: 10.0,
        color: [255, 0, 0, 128],
    };
    assert!(fog_calls_e0234(&sh, &sh).is_empty(), "全同零发射");
    let mut st = sh;
    st.mode = 1;
    st.start = 0.2;
    st.color = [200, 0, 0, 128];
    let calls = fog_calls_e0234(&st, &sh);
    assert_eq!(
        calls,
        vec![
            FogCallE0234::Mode(0x800),
            FogCallE0234::Start(0.2),
            FogCallE0234::Color([200.0 * 0.003_921_569, 0.0, 0.0, 128.0 * 0.003_921_569]),
        ],
        "变字段按体序发射（end/density 未变不发射）"
    );
    // 全字段变：体序 mode→start→end→density→color。
    let mut all = sh;
    all.mode = 2;
    all.start = 1.0;
    all.end = 7000.0;
    all.density = 1.0;
    all.color = [0, 0, 0, 0];
    assert_eq!(
        fog_calls_e0234(&all, &sh),
        vec![
            FogCallE0234::Mode(0x801),
            FogCallE0234::Start(1.0),
            FogCallE0234::End(7000.0),
            FogCallE0234::Density(1.0),
            FogCallE0234::Color([0.0; 4]),
        ],
        "主菜单雾读数（起 0 终 7000 密 1）的发射序"
    );
    // 模式越界=该字段跳过（其余照常）。
    let mut bad = sh;
    bad.mode = 7;
    let calls2 = fog_calls_e0234(&bad, &sh);
    assert!(calls2.is_empty() || !calls2.iter().any(|c| matches!(c, FogCallE0234::Mode(_))));
}

/// 深度/杂项位域解码真值表（u 轮勘误后：位0=GL_LIGHTING/位1=FOG 偏好驱
/// 动/位3=DepthMask；位 5 死支；无差异零发射）。
#[test]
fn depth_bits_deep_read() {
    use war3::render::device::{depth_bit_calls_e0234, DepthBitCallE0234};
    assert!(
        depth_bit_calls_e0234(0b0, 0b0, true).is_empty(),
        "无差异零发射"
    );
    // 位0=GL_LIGHTING（0xb50——u 轮勘误）。
    assert_eq!(
        depth_bit_calls_e0234(1, 0, true),
        vec![DepthBitCallE0234::Lighting(true)],
        "位0=光照总开关开"
    );
    assert_eq!(
        depth_bit_calls_e0234(0, 1, true),
        vec![DepthBitCallE0234::Lighting(false)]
    );
    // 位1=FOG：使能值=NoFog 偏好读数非位值（u 轮定谳——NoFog 实装点）。
    assert_eq!(
        depth_bit_calls_e0234(1 << 1, 0, false),
        vec![DepthBitCallE0234::FogFromPref(false)],
        "偏好 0=glDisable(GL_FOG)（NoFog 生效）"
    );
    assert_eq!(
        depth_bit_calls_e0234(0, 1 << 1, true),
        vec![DepthBitCallE0234::FogFromPref(true)]
    );
    assert_eq!(
        depth_bit_calls_e0234(1 << 2, 0, true),
        vec![DepthBitCallE0234::DepthFunc(0x207)],
        "位2 值1=GL_ALWAYS"
    );
    assert_eq!(
        depth_bit_calls_e0234(0, 1 << 2, true),
        vec![DepthBitCallE0234::DepthFunc(0x203)],
        "位2 值0=GL_LEQUAL"
    );
    // 位3=DepthMask（ea4d0 真身，u 轮定谳）。
    assert_eq!(
        depth_bit_calls_e0234(1 << 3, 0, true),
        vec![DepthBitCallE0234::DepthMask(true)]
    );
    assert_eq!(
        depth_bit_calls_e0234(1 << 4, 0, true),
        vec![DepthBitCallE0234::CullFace(true)],
        "位4=CULL_FACE"
    );
    // 位 5=本站点死支（原文实参恒 (0,0) 双零字面量→恒无差异不发射）。
    assert!(
        depth_bit_calls_e0234(1 << 5, 0, true).is_empty(),
        "位5 翻转零发射（死支——DrawBuffer 分支不可达）"
    );
    assert!(depth_bit_calls_e0234(0, 1 << 5, true).is_empty());
}

// ── GL 光照域深读（E-0234 m raw 深读消费——ead80 八灯环） ──

/// 光域真值：方向光取负+归一（epsilon 门）/位置光原样+1.0/双层色归一
/// （字节×scale×1/255，发射序=[+10,+9,+8,+11] 字节洗牌）/全 None 差零发射。
#[test]
fn light_domain_deep_read() {
    use war3::render::device::{
        light_calls_e0234, LightCallE0234, LightStateE0234, GL_LIGHT0_E0234, LIGHT_COUNT_E0234,
    };
    assert_eq!(LIGHT_COUNT_E0234, 8, "八灯环");
    assert_eq!(GL_LIGHT0_E0234, 0x4000);
    let l = LightStateE0234 {
        enabled: true,
        w: 0.0,
        pos: [3.0, 4.0, 0.0], // len=5（≠1 → 归一路径）
        diffuse: [0x64, 0xc8, 0x96, 0xff],
        diffuse_scale: 1.0,
        specular: [0xff, 0, 0, 0x80],
        specular_scale: 2.0,
    };
    // 方向光：xyz 取负后归一（len=5→[−0.6,−0.8,0,0]）。
    let calls = light_calls_e0234(&l, false, true, false, false, None);
    assert_eq!(
        calls,
        vec![LightCallE0234::PositionDirectional([-0.6, -0.8, 0.0, 0.0])]
    );
    // 位置光：原样+1.0。
    let mut p = l;
    p.w = 1.0;
    assert_eq!(
        light_calls_e0234(&p, false, true, false, false, None),
        vec![LightCallE0234::PositionPositional([3.0, 4.0, 0.0, 1.0])]
    );
    // 已归一向量（len≈1 < epsilon）不重归一：仅取负。
    let mut u = l;
    u.pos = [1.0, 0.0, 0.0];
    assert_eq!(
        light_calls_e0234(&u, false, true, false, false, None),
        vec![LightCallE0234::PositionDirectional([-1.0, 0.0, 0.0, 0.0])]
    );
    // 双层色归一：发射序=[+10,+9,+8,+11]×(scale×1/255)。
    let d = light_calls_e0234(&l, false, false, true, true, None);
    let k = 0.003_921_569f32;
    assert_eq!(
        d,
        vec![
            LightCallE0234::Diffuse([
                0x96 as f32 * k,
                0xc8 as f32 * k,
                0x64 as f32 * k,
                0xff as f32 * k
            ]),
            LightCallE0234::Specular([0.0, 0.0, 0xff as f32 * 2.0 * k, 0x80 as f32 * 2.0 * k]),
        ]
    );
    // 使能差+全 None 差零发射。
    assert_eq!(
        light_calls_e0234(&l, true, false, false, false, None),
        vec![LightCallE0234::Enable(true)]
    );
    assert!(light_calls_e0234(&l, false, false, false, false, None).is_empty());
}

/// 衰减对补全（u 轮）：全局对差→逐灯尾段发射（CONSTANT/LINEAR）。
#[test]
fn light_attenuation_pair() {
    use war3::render::device::{light_calls_e0234, LightCallE0234, LightStateE0234};
    let l = LightStateE0234 {
        enabled: true,
        w: 1.0,
        pos: [0.0, 0.0, 1.0],
        diffuse: [0; 4],
        diffuse_scale: 1.0,
        specular: [0; 4],
        specular_scale: 1.0,
    };
    assert_eq!(
        light_calls_e0234(&l, false, false, false, false, Some((1.0, 0.09))),
        vec![
            LightCallE0234::ConstantAttenuation(1.0),
            LightCallE0234::LinearAttenuation(0.09)
        ],
        "全局对差=逐灯尾段发射（体序）"
    );
    assert!(light_calls_e0234(&l, false, false, false, false, None).is_empty());
}
