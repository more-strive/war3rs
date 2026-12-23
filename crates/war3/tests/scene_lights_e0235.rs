//! 区域灯计算站对合测试（E-0235 增补 bb..bk 消费刀·w40 R2）。
//!
//! 对合面：cc650 施加环上界（`CMP ESI,0x8`）与 ead80 八灯环
//! （`LIGHT_COUNT_E0234`）计数一致；禁用槽动作与 `light_calls_e0234`
//! 的 `Enable(false)` 调用形动作序对合。**值映射边界**：九 dword
//! （CGxuLight `[0..8]`）→ead80 逻辑域（LightStateE0234 字段）的
//! dword 级对应未证——本测试仅做动作/计数对合，不做值投影。

use war3::render::device::submitband::{light_calls_e0234, LightStateE0234, LIGHT_COUNT_E0234};
use war3::render::scene_lights::{
    slot_apply_order, AttenCoeffs, CgxuLight, SlotApply, LIGHT_SLOT_COUNT_E0235,
};

fn light(overrides: impl FnOnce(&mut CgxuLight)) -> CgxuLight {
    let mut l = CgxuLight {
        enabled: true,
        atten_gate: true,
        pos: [3.0, 4.0, 0.0],
        unk_5: 0,
        unk_6: 0,
        base: 0.5,
        intensity: 100.0,
        weight: 0.0,
    };
    overrides(&mut l);
    l
}

#[test]
fn slot_ring_counts_agree_with_e0234() {
    assert_eq!(
        LIGHT_SLOT_COUNT_E0235, LIGHT_COUNT_E0234,
        "cc650 施加环上界 == ead80 八灯环"
    );
}

#[test]
fn disable_slot_projects_enable_false_call() {
    // 施加序的禁用槽 → 设备侧 Enable(false) 调用形（动作序对合；值
    // 映射未证不投影色/位域）。
    let off = LightStateE0234 {
        enabled: false,
        w: 1.0,
        pos: [0.0; 3],
        diffuse: [0; 4],
        diffuse_scale: 0.0,
        specular: [0; 4],
        specular_scale: 0.0,
    };
    let calls = light_calls_e0234(&off, true, false, false, false, None);
    assert_eq!(calls.len(), 1);
    assert!(matches!(
        calls[0],
        war3::render::device::submitband::LightCallE0234::Enable(false)
    ));
    // 施加序 3 灯=3 SetLight+5 Disable；禁用段与 8 槽环总数一致。
    let order = slot_apply_order(3);
    let sets = order
        .iter()
        .filter(|a| matches!(a, SlotApply::SetLight { .. }))
        .count();
    let disables = order
        .iter()
        .filter(|a| matches!(a, SlotApply::Disable { .. }))
        .count();
    assert_eq!((sets, disables), (3, 5));
    assert_eq!(sets + disables, LIGHT_COUNT_E0234);
}

#[test]
fn tile_frame_evaluation_pipeline_shape() {
    // cc650 帧形态：键→帧戳门→逐灯计算（禁用/原位 (0,0,1) 点光跳过；方向光计 intensity+base）→施加序。
    // 双跑确定性（纯函数）：同输入同输出。
    let mut lights = vec![
        light(|l| l.pos = [0.0, 0.0, 1.0]), // 点光原位 (0,0,1)：跳过不写 weight
        light(|l| {
            l.atten_gate = false;
            l.base = 2.0;
            l.intensity = 97.5;
        }), // 恒强度：97.5+2=99.5 (f32)
        light(|l| l.enabled = false),       // 禁用：保留原值
        light(|_l| {}),                     // 衰减：d=5 → 100/14+0.5 (f32)
    ];
    lights[2].weight = 7.0;
    let coeffs = AttenCoeffs { a: 0.5, b: 0.25 };
    for l in lights.iter_mut() {
        war3::render::scene_lights::evaluate_tile_intensity(l, [0.0; 3], coeffs);
    }
    assert_eq!(lights[0].weight, 0.0);
    assert_eq!(lights[1].weight, 99.5);
    assert_eq!(lights[2].weight, 7.0);
    let expected = 100.0f32 / 14.75 + 0.5;
    assert_eq!(lights[3].weight.to_bits(), expected.to_bits());
    // 施加上界=激活槽数钳制（puVar3[7] ≤ DAT_6fbba178−1 面：调用方输入）。
    assert_eq!(slot_apply_order(4).len(), LIGHT_SLOT_COUNT_E0235);
}
