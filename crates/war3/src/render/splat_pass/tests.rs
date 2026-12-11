//! 叠层 splat 纯语义函数单测（2026-12-11 第三轮拆分班自根文件外移；`use super::*` 语义不变）。

use super::*;

#[test]
fn e5_e6_e7_e10_pure_models() {
    // E5a/E5b
    for c in 0..6u32 {
        assert_eq!(splat_texture_flags(c), if c == 4 { 0x02 } else { 0x01 });
    }
    assert_eq!(
        splat_texture_path(0, "foo.blp"),
        "ReplaceableTextures\\Shadows\\foo.blp"
    );
    assert_eq!(splat_texture_path(4, "foo.blp"), "foo.blp");
    assert!(splat_texture_cache_flags_match(0x01, 0xdead_bec1));
    assert!(!splat_texture_cache_flags_match(0x01, 0x02));

    // E6b alpha threshold
    assert_eq!(SPLAT_ALPHA_REF_BITS, 0x3c80_8081);
    assert_eq!(
        (4.0_f32 * f32::from_bits(INV255_BITS)).to_bits(),
        SPLAT_ALPHA_REF_BITS
    );

    // E7a/E7b BGRA -> RGBA shuffle
    let pv: Vec<u8> = [0x1122_3344u32, 0xaa55_6677, 0xff80_4020]
        .into_iter()
        .flat_map(bgra_dword_to_rgba_bytes)
        .collect();
    assert_eq!(
        pv,
        [0x22, 0x33, 0x44, 0x11, 0x55, 0x66, 0x77, 0xaa, 0x80, 0x40, 0x20, 0xff]
    );
    assert_eq!(
        bgra_dword_to_rgba_bytes(0xaa10_2030),
        [0x10, 0x20, 0x30, 0xaa]
    );

    // E10 hardware GL_FOG sync
    let mut sync = GlFogSync::new(GlFogState {
        style: 1,
        start: 20000.0,
        end: 50000.0,
        density: 0.0,
        color_argb: 0,
    });
    let desired = GlFogState {
        style: 0,
        start: 3000.0,
        end: 5000.0,
        density: 0.5,
        color_argb: 0xff10_2030,
    };
    let p1 = sync.sync(&desired);
    assert_eq!(p1.len(), 5);
    assert_eq!(p1[0], GlFogCall::FogMode(GL_FOG_MODE_LINEAR));
    assert_eq!(p1[1], GlFogCall::FogStart(3000.0));
    assert_eq!(p1[2], GlFogCall::FogEnd(5000.0));
    assert_eq!(p1[3], GlFogCall::FogDensity(0.5));
    assert!(sync.sync(&desired).is_empty(), "次跑幂等零发");
}
