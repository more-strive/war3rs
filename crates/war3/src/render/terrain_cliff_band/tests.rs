use super::geom_text::hxs;
use super::*;

fn hxs_str(v: &[f32]) -> String {
    hxs(v)
}

/// 地址与常量位型锚。
#[test]
fn anchors() {
    assert_eq!(FN_PLACE_HL, 0x6f742080);
    assert_eq!(FN_PLACE_LETTER, 0x6f73f610);
    assert_eq!(FN_TRANSFORM_ENTRY, 0x6f73e130);
    assert_eq!(FN_BILINEAR, 0x6f72c2f0);
    assert_eq!(ORIENTATION_TABLE_VA, 0x6fa58408);
    assert_eq!(PLACE_ANGLE.to_bits(), 0xbfc9_0fdb);
    assert_eq!(LAYER_ADDENDUM, -256.0);
    assert_eq!(WRITEBACK_EPS, 2.0f32.powi(-22));
    assert_eq!(type_texture_flags(0), 0x11);
    assert_eq!(type_texture_flags(7), 0x11);
    assert_eq!(type_texture_flags(0x2a), (0x2a & !0x2e) | 0x11);
    for t in 0..16u32 {
        assert_eq!(type_texture_flags(t), 0x11);
    }
    assert_eq!(EntryKind::Hl.byte(), 1);
    assert_eq!(EntryKind::Letter.byte(), 0);
    assert!(EntryKind::Hl.bit0());
    assert!(!EntryKind::Letter.bit0());
}

/// 放置形位型锚（I-N-2）。
#[test]
fn placement_form_anchor() {
    let pos = [1234.5f32, -567.25, 0.0];
    let r = mat_axis_angle(PLACE_ANGLE, PLACE_AXIS, true);
    assert_eq!(
        hxs_str(&r),
        "b33bbd2e bf800000 00000000 00000000 3f800000 b33bbd2e 00000000 00000000 \
             00000000 00000000 3f7fffff 00000000 00000000 00000000 00000000 3f800000"
    );
    let mut mv = mat_identity();
    mat_translate(&mut mv, pos);
    mat_rotate_into(&mut mv, PLACE_ANGLE, PLACE_AXIS, true);
    assert_eq!(hxs_str(&mv[12..15]), hxs_str(&pos));
    assert_eq!(
        hxs_str(&mat_transform(&mv, [0.0, 0.0, 0.0])),
        "449a5000 c40dd000 00000000"
    );
    let mut mn = mat_identity();
    mat_rotate_into(&mut mn, PLACE_ANGLE, PLACE_AXIS, true);
    assert_eq!(
        hxs_str(&mat_transform(&mn, [0.0, 0.0, 1.0])),
        "00000000 00000000 3f7fffff"
    );
}

/// 门与双线性样例（I-N-4）。
#[test]
fn gates_and_bilinear_samples() {
    assert!(near_corner_gate(1.0, 1.0));
    assert!(!near_corner_gate(4.0, 64.0));
    assert!(writeback_gate(0.0, 2.384_185_8e-07));
    assert!(!writeback_gate(0.0, 1.192_092_9e-07));
    let mut io = [32.0f32, 64.0, 5.0];
    let n = [
        [0.0, 0.0, 1.0],
        [0.1, 0.0, 0.99],
        [0.0, 0.2, 0.98],
        [-0.3, 0.3, 0.9],
    ];
    let (gate, normal) = bilinear(&mut io, &[50.0, 64.0, 40.0, 88.0], true, &n);
    assert!(gate);
    assert_eq!(io[2].to_bits(), 0x4267_0000);
    assert_eq!(hxs_str(&normal.unwrap()), "bccfcf96 3de9c988 3f7e3e5e");
    assert_eq!(cvttss2si(f32::NAN), i32::MIN);
    assert_eq!(cvttss2si(-0.5), 0);
}

/// cvttss2si 的整数不定值。
#[test]
fn cvtt_indefinite() {
    assert_eq!(cvttss2si(f32::INFINITY), i32::MIN);
    assert_eq!(cvttss2si(2147483648.0), i32::MIN);
}
