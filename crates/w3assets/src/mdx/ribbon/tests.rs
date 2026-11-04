//! RIBB 解析的合成字节测试（不依赖安装目录语料）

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

fn record(name: &str, statics: &mut Vec<u8>, tracks: &[u8]) -> Vec<u8> {
    let mut node = Vec::new();
    put_name(&mut node, name);
    put_i32(&mut node, 9);
    put_i32(&mut node, 4);
    put_u32(&mut node, 0x4000);
    let mut out = Vec::new();
    put_u32(
        &mut out,
        (8 + node.len() + STATIC_LEN + tracks.len()) as u32,
    );
    put_u32(&mut out, (4 + node.len()) as u32);
    out.extend_from_slice(&node);
    statics.truncate(STATIC_LEN);
    out.extend_from_slice(statics);
    out.extend_from_slice(tracks);
    out
}

/// 52 B 静态块：heightAbove/Below 30/10、alpha 0.5、色白、life 2s、
/// textureSlot 1、rate 3、rows 1、columns 4、materialId 2、gravity 0
fn sample_statics() -> Vec<u8> {
    let mut s = Vec::new();
    put_f32(&mut s, 30.0);
    put_f32(&mut s, 10.0);
    put_f32(&mut s, 0.5);
    for f in [1.0f32, 1.0, 1.0] {
        put_f32(&mut s, f);
    }
    put_f32(&mut s, 2.0);
    put_u32(&mut s, 1);
    put_u32(&mut s, 3);
    put_u32(&mut s, 1);
    put_u32(&mut s, 4);
    put_i32(&mut s, 2);
    put_f32(&mut s, 0.0);
    assert_eq!(s.len(), STATIC_LEN);
    s
}

#[test]
fn parses_statics_and_tracks() {
    // KRHA + KRVS 两条尾随轨道
    let mut tracks = Vec::new();
    tracks.extend_from_slice(b"KRHA");
    put_u32(&mut tracks, 2);
    put_u32(&mut tracks, 1);
    put_i32(&mut tracks, -1);
    put_u32(&mut tracks, 0);
    put_f32(&mut tracks, 30.0);
    put_u32(&mut tracks, 1000);
    put_f32(&mut tracks, 60.0);
    tracks.extend_from_slice(b"KRVS");
    put_u32(&mut tracks, 1);
    put_u32(&mut tracks, 0);
    put_i32(&mut tracks, -1);
    put_u32(&mut tracks, 500);
    put_f32(&mut tracks, 1.0);

    let payload = record("BlizRibbon01", &mut sample_statics(), &tracks);
    let out = parse(&payload).expect("应能解析");
    assert_eq!(out.len(), 1);
    let e = &out[0];
    assert_eq!(e.base.name, "BlizRibbon01");
    assert_eq!(e.base.parent_id, 4);
    assert_eq!(e.height_above, 30.0);
    assert_eq!(e.height_below, 10.0);
    assert_eq!(e.alpha, 0.5);
    assert_eq!(e.material_id, 2);
    assert_eq!(e.emission_rate, 3);
    assert_eq!(e.life_span, 2.0);
    assert_eq!(e.columns, 4);
    // KRHA：范围内插值、范围外回静态
    assert!((e.height_above_at(500.0) - 45.0).abs() < 1e-4);
    assert_eq!(e.height_above_at(2000.0), 30.0);
    // KRVS 单帧：可见性夹端点
    assert_eq!(e.visible_at(0.0), 1.0);
}

#[test]
fn krtx_stored_not_dropped() {
    let mut tracks = Vec::new();
    tracks.extend_from_slice(b"KRTX");
    put_u32(&mut tracks, 1);
    put_u32(&mut tracks, 0);
    put_i32(&mut tracks, -1);
    put_u32(&mut tracks, 0);
    put_u32(&mut tracks, 7);
    let payload = record("r", &mut sample_statics(), &tracks);
    let e = &parse(&payload).unwrap()[0];
    assert_eq!(e.texture_slot_track.keys.len(), 1);
    assert_eq!(e.texture_slot_track.eval(0.0), Some(7));
}

#[test]
fn static_block_is_52_not_56() {
    // 回归锁：静态宽若是 56（viewer getByteLength 的笔误），首条轨道 tag 会被
    // 淹掉 4 字节，本测试的 KRHA 就读不出来
    let mut tracks = Vec::new();
    tracks.extend_from_slice(b"KRHA");
    put_u32(&mut tracks, 1);
    put_u32(&mut tracks, 0);
    put_i32(&mut tracks, -1);
    put_u32(&mut tracks, 0);
    put_f32(&mut tracks, 8.0);
    let payload = record("r", &mut sample_statics(), &tracks);
    let e = &parse(&payload).unwrap()[0];
    assert_eq!(e.height_above_track.keys.len(), 1);
}
