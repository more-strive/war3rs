//! 节点解析与轨道求值的单元测试（合成字节，不依赖安装目录语料）

use super::*;

use super::*;

fn put_u32(v: &mut Vec<u8>, x: u32) {
    v.extend_from_slice(&x.to_le_bytes());
}
fn put_f32(v: &mut Vec<u8>, x: f32) {
    v.extend_from_slice(&x.to_le_bytes());
}
fn put_name(v: &mut Vec<u8>, s: &str) {
    let mut buf = [0u8; NAME_LEN];
    buf[..s.len()].copy_from_slice(s.as_bytes());
    v.extend_from_slice(&buf);
}

/// 一段 vec3 轨道（Hermite 带切线）
fn vec3_track(interp: u32, keys: &[(u32, [f32; 3], [f32; 3])]) -> Vec<u8> {
    let mut v = Vec::new();
    v.extend_from_slice(b"KGTR");
    put_u32(&mut v, keys.len() as u32);
    put_u32(&mut v, interp);
    put_u32(&mut v, u32::MAX); // globalSeq = -1
    for (frame, value, out_tan) in keys {
        put_u32(&mut v, *frame);
        for c in value {
            put_f32(&mut v, *c);
        }
        if interp > 1 {
            for _ in 0..3 {
                put_f32(&mut v, 0.0);
            }
            for c in out_tan {
                put_f32(&mut v, *c);
            }
        }
    }
    v
}

fn bone_bytes(name: &str, parent: i32, tracks: &[u8], kind: NodeKind) -> Vec<u8> {
    let mut body = Vec::new();
    put_name(&mut body, name);
    put_u32(&mut body, 0); // objectId
    body.extend_from_slice(&parent.to_le_bytes());
    put_u32(&mut body, 0); // flags
    body.extend_from_slice(tracks);
    let mut out = Vec::new();
    put_u32(&mut out, (body.len() + 4) as u32);
    out.extend_from_slice(&body);
    if kind == NodeKind::Bone {
        out.extend_from_slice(&(-1i32).to_le_bytes());
        out.extend_from_slice(&(-1i32).to_le_bytes());
    }
    out
}

#[test]
fn parses_node_with_track() {
    let track = vec3_track(
        1,
        &[
            (0, [0.0, 0.0, 0.0], [0.0; 3]),
            (100, [10.0, 0.0, 0.0], [0.0; 3]),
        ],
    );
    let payload = bone_bytes("Bone_Test", 3, &track, NodeKind::Bone);
    let nodes = parse(&payload, NodeKind::Bone).unwrap();

    assert_eq!(nodes.len(), 1);
    let n = &nodes[0];
    assert_eq!(n.name, "Bone_Test");
    assert_eq!(n.parent_id, 3);
    assert_eq!(n.translation.keys.len(), 2);
    assert_eq!(n.geoset_id, -1);
    // 中点线性插值
    let mid = n.translation.eval(50.0).unwrap();
    assert!((mid[0] - 5.0).abs() < 1e-5, "{mid:?}");
}

#[test]
fn clamps_outside_key_range() {
    let track = vec3_track(
        1,
        &[
            (100, [1.0, 0.0, 0.0], [0.0; 3]),
            (200, [2.0, 0.0, 0.0], [0.0; 3]),
        ],
    );
    let payload = bone_bytes("n", -1, &track, NodeKind::Bone);
    let n = &parse(&payload, NodeKind::Bone).unwrap()[0];
    assert_eq!(n.translation.eval(0.0).unwrap()[0], 1.0);
    assert_eq!(n.translation.eval(9999.0).unwrap()[0], 2.0);
}

/// Hermite 的切线是**归一化系数**，不乘帧间隔。
/// 若乘了 dt，这里会得到 100 而不是 5（位移放大两个数量级）。
#[test]
fn hermite_tangents_are_not_scaled_by_dt() {
    let track = vec3_track(
        2,
        &[
            (0, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
            (100, [10.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
        ],
    );
    let payload = bone_bytes("n", -1, &track, NodeKind::Bone);
    let n = &parse(&payload, NodeKind::Bone).unwrap()[0];

    let mid = n.translation.eval(50.0).unwrap();
    // h00=0.5 h10=0.125 h01=0.5 h11=-0.125；本构造只给 key0 的 outTan=1，
    // key1 的 inTan=0 → 0.5*0 + 0.125*1 + 0.5*10 + 0 = 5.125。
    // 若按"切线乘 dt"实现，这里会是 5 + 0.125*100 = 17.5，位移直接放大。
    assert!(
        (mid[0] - 5.125).abs() < 1e-4,
        "Hermite 中点应约 5.125，实得 {mid:?}"
    );
}

#[test]
fn helper_has_no_geoset_tail() {
    let payload = bone_bytes("hp", -1, &[], NodeKind::Helper);
    let nodes = parse(&payload, NodeKind::Helper).unwrap();
    assert_eq!(nodes.len(), 1);
    assert_eq!(nodes[0].geoset_id, -1);
}

#[test]
fn rejects_unknown_track() {
    let mut track = Vec::new();
    track.extend_from_slice(b"XXXX");
    put_u32(&mut track, 1);
    put_u32(&mut track, 1);
    put_u32(&mut track, u32::MAX);
    let payload = bone_bytes("n", -1, &track, NodeKind::Bone);
    assert!(parse(&payload, NodeKind::Bone).is_err());
}

#[test]
fn rejects_oversized_node() {
    let mut payload = Vec::new();
    put_u32(&mut payload, 100_000);
    payload.resize(16, 0);
    assert!(parse(&payload, NodeKind::Bone).is_err());
}
