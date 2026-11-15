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
