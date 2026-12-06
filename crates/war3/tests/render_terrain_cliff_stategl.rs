//! W11 GL 站验收（E-0300 增补十 A/B/C 纯消费；零新 REA job）。
//!
//! 证据契约=`crates/war3/src/render/terrain_cliff_glstate.rs`／`terrain_cliff_fallback.rs`
//! 模块文档；预期值＝生成器 `evidence/parsers/e0300-w11-vectors.py` 用 uc_emu32 跑 Game.dll
//! 真字节直接产出 [`vectors`]（极性／差量门／alpha／类号索引／混合表），本文件不手算任何值。
//!
//! 验收面：
//! 1. 极性三组与类号/混合/alpha 表＝真字节向量（模块常量逐值相等）；
//! 2. 投影 pass 首施放 6 位→纹理单元＋混合＋材质尾段＝15 调用，二次 at-rest 仅尾段 9 调用；
//! 3. 真实链投影→回退类 4→回退类 2：逐位差量调用序＝`DIFF_0_TO_8`／`DIFF_8_TO_D` 向量；
//! 4. 0xa0 回退对象调用流字段（state／blend／mode／count）与注册表门序。

#[path = "render_terrain_cliff_stategl/vectors.rs"]
mod vectors;

use war3::render::terrain_cliff_device::{DeviceCall, VertexFormat};
use war3::render::terrain_cliff_fallback::{
    fallback_calls, fallback_pass_calls, FallbackObject, FallbackRegistry, SLOT_GATE_40,
    SLOT_VISIBLE,
};
use war3::render::terrain_cliff_glstate::{
    alpha_ref, blend_calls, effective, effective_mask, fallback_class, fallback_station,
    material_reset_ad, projection_effective, projection_station, texture_unit_calls, DeviceState,
    FallbackDraw, GlCall, UnitState, ALPHAREF_TABLE, APPLIER_MASK, BASE_INIT, BLEND_TABLE,
    CLASS_FMT, CLASS_STATE, FALLBACK_BLEND_MODE, FALLBACK_DRAW_MODE, GL_ALWAYS, GL_BACK,
    GL_CULL_FACE, GL_FOG, GL_FRONT, GL_LEQUAL, GL_LIGHTING, PROJECTION_BLEND_MODE,
    PROJECTION_RECORD, PROJECTION_UNIT_MODE,
};
use war3::render::terrain_cliff_model::TextureKey;

/// 逐位施加调用（施加位→GL 枚举，与 `DeviceState::apply` 的位序表一致）。
fn applier(bit: usize, on: bool) -> GlCall {
    let cap = |c: u32| {
        if on {
            GlCall::Enable(c)
        } else {
            GlCall::Disable(c)
        }
    };
    match bit {
        0 => cap(GL_LIGHTING),
        1 => cap(GL_FOG),
        2 => GlCall::DepthFunc(if on { GL_LEQUAL } else { GL_ALWAYS }),
        3 => GlCall::DepthMask(on),
        4 => cap(GL_CULL_FACE),
        _ => GlCall::DrawBuffer(if on { GL_BACK } else { GL_FRONT }),
    }
}

/// 差量向量→应有施加调用序。
fn expected_appliers(diff: &[(bool, bool); 6]) -> Vec<GlCall> {
    diff.iter()
        .enumerate()
        .filter(|(_, (needs, _))| *needs)
        .map(|(bit, (_, on))| applier(bit, *on))
        .collect()
}

/// 纹理单元（mode 1）＋混合（档）＋材质复位尾段。
fn expected_tail(texture: u32, blend: u32) -> Vec<GlCall> {
    let mut out = texture_unit_calls(&[UnitState {
        mode: PROJECTION_UNIT_MODE,
        texture,
    }]);
    out.extend(blend_calls(blend));
    out.push(material_reset_ad());
    out
}

/// 极性三组与静态表＝真字节向量。
#[test]
fn polarity_and_tables_match_vectors() {
    for (record, bits) in [
        (PROJECTION_RECORD, vectors::PROJ_BITS),
        (0x8, vectors::FB4_BITS),
        (0xd, vectors::FB2_BITS),
    ] {
        let got = [0, 1, 2, 3, 4, 5].map(|b| effective(BASE_INIT, record, b));
        assert_eq!(got, bits, "record=0x{record:x}");
        let mask: u32 = got
            .iter()
            .enumerate()
            .filter(|(_, on)| **on)
            .fold(0, |m, (b, _)| m | (1 << b));
        assert_eq!(effective_mask(BASE_INIT, record) & APPLIER_MASK, mask);
    }
    assert_eq!(projection_effective(), vectors::PROJ_BITS);
    // W13 / E-0300 增补十一 Q5：ALPHAREF 与 BLEND 表均收紧为合法 6 项（mode 0..=5）；
    // vectors::ALPHA[6..8] 为独立全局色深 0x20，vectors::BLEND[12..14] 为相邻 FOG_MODE。
    assert_eq!(
        ALPHAREF_TABLE,
        [
            vectors::ALPHA[0] as u8,
            vectors::ALPHA[1] as u8,
            vectors::ALPHA[2] as u8,
            vectors::ALPHA[3] as u8,
            vectors::ALPHA[4] as u8,
            vectors::ALPHA[5] as u8,
        ]
    );
    for mode in 0..6usize {
        assert_eq!(
            BLEND_TABLE[mode],
            (vectors::BLEND[mode], vectors::BLEND[6 + mode]),
            "mode={mode}"
        );
        assert_eq!(
            alpha_ref(mode as u32),
            Some(vectors::ALPHA[mode] as u8),
            "mode={mode}"
        );
    }
    assert_eq!(alpha_ref(6), None);
    assert_eq!(alpha_ref(7), None);
    assert_eq!(CLASS_STATE, vectors::CLASS_STATE);
    assert_eq!(CLASS_FMT, vectors::CLASS_FMT);
}

/// 投影 pass：W12-4 上电态 `fresh()`（`shadow_base=0x7f, shadow_record=0, depth_mask=true`）
/// 建上下文已由 `FUN_6f0ea500` 重放 `(0x7f, 0)`，故首调投影 pass 早退 6 位、只发 9 条尾段；
/// 零 shadow `with_shadows(0x7f, 0, 0, 0)` 触发全 6 位＋尾段 15 条。
#[test]
fn projection_station_real_chain() {
    let unit = 0x2600;
    let mut st = DeviceState::fresh();
    assert!(
        st.at_rest(),
        "W12-4 上电 shadow=(0x7f,0) 已与 (0x7f,0) 一致"
    );
    let first = projection_station(&mut st, unit);
    assert_eq!(first, expected_tail(unit, PROJECTION_BLEND_MODE));
    assert_eq!(first.len(), 9);

    let mut cold = DeviceState::with_shadows(BASE_INIT, 0, 0, 0);
    let calls = projection_station(&mut cold, unit);
    let mut want: Vec<GlCall> = vectors::PROJ_BITS
        .iter()
        .enumerate()
        .filter(|(_, on)| **on)
        .map(|(bit, on)| applier(bit, *on))
        .collect();
    want.extend(expected_tail(unit, PROJECTION_BLEND_MODE));
    assert_eq!(calls, want);
    assert_eq!(calls.len(), 15, "6 位＋纹理 4＋混合 4＋材质 1");
    assert!(cold.at_rest());
    let again = projection_station(&mut cold, unit);
    assert_eq!(again, expected_tail(unit, PROJECTION_BLEND_MODE));
    assert_eq!(again.len(), 9);
}

/// 真实链：投影 → 回退类 4（record 0x8）→ 回退类 2（record 0xd）；差量调用序＝真字节向量。
#[test]
fn fallback_station_real_chain() {
    let unit = 0x1234;
    let mut st = DeviceState::fresh();
    let _ = projection_station(&mut st, unit);
    let fb4 = fallback_class(4, 0).unwrap();
    assert_eq!(fb4.bits, vectors::FB4_BITS);
    assert_eq!(
        (fb4.state, fb4.fmt),
        (vectors::CLASS_STATE[4], vectors::CLASS_FMT[4])
    );
    let draw = FallbackDraw {
        class: 4,
        bit9: 0,
        constant_color: true,
        vertex_count: 4,
        index_count: 6,
    };
    let calls = fallback_station(&mut st, unit, draw).unwrap();
    let mut want = expected_appliers(&vectors::DIFF_0_TO_8);
    want.extend(expected_tail(unit, fb4.fmt));
    assert_eq!(calls, want, "类 4 首施放＝差量 0→0x8（bit3 关 DepthMask）");
    let fb2 = fallback_class(2, 0).unwrap();
    assert_eq!(fb2.bits, vectors::FB2_BITS);
    let calls = fallback_station(&mut st, unit, FallbackDraw { class: 2, ..draw }).unwrap();
    let mut want = expected_appliers(&vectors::DIFF_8_TO_D);
    want.extend(expected_tail(unit, fb2.fmt));
    assert_eq!(
        calls, want,
        "类 4→2＝差量 0x8→0xd（bit0 关 Lighting、bit2 ALWAYS）"
    );
    assert!(fallback_class(6, 0).is_none());
    assert!(fallback_class(4, 2).is_none());
}

/// 0xa0 回退对象：调用流字段绑定类号表／混合档／带绘制；注册表门序。
/// （SPLAT-W：V6 位级发射序＝格式→顶点流→绑定→绘制→结束；槽记录按增补（SPLAT-EV）
/// A 节渲染侧字段扩展——色分支改 `color_count==vertex_count` 判逐顶点〔勘误②〕，
/// 旧 `constant_color: true`（当时 stride=4）字节语义等价改锚。）
#[test]
fn fallback_calls_and_registry() {
    let obj = FallbackObject {
        class: 4,
        flags: SLOT_VISIBLE | SLOT_GATE_40,
        texture: Some(TextureKey::DefaultBucket),
        vertex_count: 4,
        index_count: 6,
        color_count: 4,
        ..FallbackObject::default()
    };
    let calls = fallback_calls(&obj).unwrap();
    assert_eq!(calls.len(), 5);
    assert_eq!(
        calls[0],
        DeviceCall::SetVertexFormat(VertexFormat::FALLBACK)
    );
    match &calls[2] {
        DeviceCall::BindTexture { state, blend, .. } => {
            assert_eq!(
                (*state, *blend),
                (vectors::CLASS_STATE[4], FALLBACK_BLEND_MODE)
            );
        }
        other => panic!("bind 位序不符：{other:?}"),
    }
    match &calls[3] {
        DeviceCall::DrawIndexed { mode, count } => {
            assert_eq!((*mode, *count), (FALLBACK_DRAW_MODE, 6));
        }
        other => panic!("draw 位序不符：{other:?}"),
    }
    assert_eq!(calls[4], DeviceCall::EndBatch);

    let mut reg = FallbackRegistry::new();
    reg.clone_append(&obj);
    reg.clone_append(&FallbackObject {
        flags: SLOT_VISIBLE | SLOT_GATE_40,
        ..obj.clone()
    });
    assert_eq!(reg.iter_gate(4, 0, false), [0, 1]);
    let pass = fallback_pass_calls(&reg, 4, 0, false);
    assert_eq!(pass.len(), 2);
    assert_eq!(pass[0].1, calls);
}
