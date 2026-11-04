//! PRE2 解析的合成字节测试（不依赖安装目录语料）

use super::*;

fn put_u32(v: &mut Vec<u8>, x: u32) {
    v.extend_from_slice(&x.to_le_bytes());
}
fn put_i32(v: &mut Vec<u8>, x: i32) {
    v.extend_from_slice(&x.to_le_bytes());
}
fn put_f32(v: &mut Vec<u8>, x: f32) {
    v.extend_from_slice(&x.to_le_bytes());
}
fn put_name(v: &mut Vec<u8>, s: &str) {
    let mut buf = [0u8; 80];
    buf[..s.len()].copy_from_slice(s.as_bytes());
    v.extend_from_slice(&buf);
}

/// 一条 KP2V 两帧轨道（Dont 插值）
fn vis_track(frames: &[(u32, f32)]) -> Vec<u8> {
    let mut v = Vec::new();
    v.extend_from_slice(b"KP2V");
    put_u32(&mut v, frames.len() as u32);
    put_u32(&mut v, 0); // Dont
    put_i32(&mut v, -1);
    for (f, a) in frames {
        put_u32(&mut v, *f);
        put_f32(&mut v, *a);
    }
    v
}

/// 拼一条 PRE2 记录：节点部（带一条 KP2V）+ 171 B 静态块 + 尾随轨道
fn record(name: &str, statics: &mut Vec<u8>, tracks: &[u8]) -> Vec<u8> {
    let mut node = Vec::new();
    put_name(&mut node, name);
    put_i32(&mut node, 5); // oid
    put_i32(&mut node, 2); // pid
    put_u32(&mut node, 0x19000); // flags：Unshaded | SortPrimsFarZ
    let node_size = 4 + node.len();
    let body_len = 4 + node.len() + STATIC_LEN + tracks.len();
    let mut out = Vec::new();
    put_u32(&mut out, (4 + body_len) as u32); // 外层 size（含自身）
    put_u32(&mut out, node_size as u32); // 节点部 size
    out.extend_from_slice(&node);
    statics.truncate(STATIC_LEN);
    out.extend_from_slice(statics);
    out.extend_from_slice(tracks);
    out
}

/// 171 B 静态块：speed 400 / variation 0 / latitude 82 / gravity 0 /
/// life 0.4 / emission 0 / width 0 / length 0 / Additive / 1×1 / Head /
/// segment 色红系 / alpha (255,180,60) / scaling (1,2,3) / textureId 3
fn sample_statics() -> Vec<u8> {
    let mut s = Vec::new();
    for f in [400.0f32, 0.0, 82.0, 0.0, 0.4, 0.0, 0.0, 0.0] {
        put_f32(&mut s, f);
    }
    put_u32(&mut s, 1); // Additive
    put_u32(&mut s, 1); // rows
    put_u32(&mut s, 1); // columns
    put_u32(&mut s, 0); // Head
    put_f32(&mut s, 0.0); // tailLength
    put_f32(&mut s, 0.35); // timeMiddle
    for c in [[0.95f32, 0.03, 0.03], [1.0, 0.05, 0.05], [0.86, 0.0, 0.0]] {
        for x in c {
            put_f32(&mut s, x);
        }
    }
    s.extend_from_slice(&[255, 180, 60]); // segmentAlphas（u8×3）
    for f in [1.0f32, 2.0, 3.0] {
        put_f32(&mut s, f);
    }
    for iv in [[0u32, 0, 1], [0, 0, 1], [0, 0, 1], [0, 0, 1]] {
        for x in iv {
            put_u32(&mut s, x);
        }
    }
    put_i32(&mut s, 3); // textureId
    put_u32(&mut s, 0); // squirt
    put_i32(&mut s, 0); // priorityPlane
    put_u32(&mut s, 0); // replaceableId
    assert_eq!(s.len(), STATIC_LEN);
    s
}

#[test]
fn parses_statics_and_tracks() {
    let track = vis_track(&[(100, 0.0), (900, 1.0)]);
    let payload = record("BlizParticle01", &mut sample_statics(), &track);
    let out = parse(&payload).expect("应能解析");
    assert_eq!(out.len(), 1);
    let e = &out[0];
    assert_eq!(e.base.name, "BlizParticle01");
    assert_eq!(e.base.object_id, 5);
    assert_eq!(e.base.parent_id, 2);
    assert_eq!(e.base.flags, 0x19000);
    assert_eq!(e.speed, 400.0);
    assert_eq!(e.latitude, 82.0);
    assert_eq!(e.life_span, 0.4);
    assert_eq!(e.blend, ParticleBlend::Additive);
    assert_eq!(e.head_or_tail, 0);
    assert_eq!(e.texture_id, 3);
    assert_eq!(e.segment_alphas, [255, 180, 60]);
    assert_eq!(e.segment_scaling, [1.0, 2.0, 3.0]);
    assert_eq!(e.segment_colors[0], [0.95, 0.03, 0.03]);
    // 可见性轨：范围内按轨、范围外（Dont 夹端点）取端值
    assert_eq!(e.visible_at(50.0), 0.0);
    assert_eq!(e.visible_at(500.0), 0.0); // Dont：保持前一帧
    assert_eq!(e.visible_at(900.0), 1.0);
    assert_eq!(e.visible_at(9999.0), 1.0);
}

#[test]
fn emission_falls_back_to_static_outside_track() {
    // KP2E 只在 1000..2000ms 生效；之外回静态 7.0
    let mut track = Vec::new();
    track.extend_from_slice(b"KP2E");
    put_u32(&mut track, 2);
    put_u32(&mut track, 1); // Linear
    put_i32(&mut track, -1);
    put_u32(&mut track, 1000);
    put_f32(&mut track, 0.0);
    put_u32(&mut track, 2000);
    put_f32(&mut track, 20.0);
    let mut st = sample_statics();
    // 静态 emissionRate 在偏移 20（第 6 个 f32）
    st[20..24].copy_from_slice(&7.0f32.to_le_bytes());
    let payload = record("e", &mut st, &track);
    let e = &parse(&payload).unwrap()[0];
    assert_eq!(e.emission_at(0.0), 7.0);
    assert_eq!(e.emission_at(3000.0), 7.0);
    assert!((e.emission_at(1500.0) - 10.0).abs() < 1e-4);
    // 无可见性轨 = 恒可见
    assert_eq!(e.visible_at(0.0), 1.0);
}

#[test]
fn rejects_short_static_block() {
    // 静态块被截断：外层 size 声称完整但节点部之后不足 171 B
    let mut node = Vec::new();
    put_name(&mut node, "x");
    put_i32(&mut node, 0);
    put_i32(&mut node, -1);
    put_u32(&mut node, 0);
    let mut out = Vec::new();
    put_u32(&mut out, (4 + 4 + node.len() + 8) as u32); // 只留 8 B 当静态
    put_u32(&mut out, (4 + node.len()) as u32);
    out.extend_from_slice(&node);
    out.extend_from_slice(&[0u8; 8]);
    assert!(parse(&out).is_err());
}
