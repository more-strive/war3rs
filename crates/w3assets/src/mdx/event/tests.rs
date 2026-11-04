//! EVTS 解析的合成字节测试（不依赖安装目录语料）

use super::*;

fn put_u32(v: &mut Vec<u8>, x: u32) {
    v.extend_from_slice(&x.to_le_bytes());
}
fn put_i32(v: &mut Vec<u8>, x: i32) {
    v.extend_from_slice(&x.to_le_bytes());
}
fn put_name(v: &mut Vec<u8>, s: &str) {
    let mut buf = [0u8; 80];
    buf[..s.len()].copy_from_slice(s.as_bytes());
    v.extend_from_slice(&buf);
}

/// 一条事件对象：节点部（无轨道）+ KEVT 帧表
fn event(name: &str, frames: &[u32]) -> Vec<u8> {
    let mut node = Vec::new();
    put_name(&mut node, name);
    put_i32(&mut node, 3);
    put_i32(&mut node, -1);
    put_u32(&mut node, 0x40000);
    let mut out = Vec::new();
    put_u32(&mut out, (4 + node.len()) as u32); // 节点部 size（无外层！）
    out.extend_from_slice(&node);
    out.extend_from_slice(b"KEVT");
    put_u32(&mut out, frames.len() as u32);
    put_i32(&mut out, -1);
    for f in frames {
        put_u32(&mut out, *f);
    }
    out
}

#[test]
fn walks_records_by_content() {
    // 两条记录背靠背——没有外层 size，只能按 KEVT 的 count 推边界
    let payload = [event("SNDXAESE", &[433]), event("SNDVFGR", &[1000, 2000])].concat();
    let out = parse(&payload).expect("应能解析");
    assert_eq!(out.len(), 2);
    assert_eq!(out[0].base.name, "SNDXAESE");
    assert_eq!(out[0].frames, vec![433]);
    assert_eq!(out[1].base.object_id, 3);
    assert_eq!(out[1].frames, vec![1000, 2000]);
    // 触发窗口
    assert!(out[0].fires_between(0.0, 500.0));
    assert!(!out[0].fires_between(500.0, 900.0));
    assert!(out[1].fires_between(1500.0, 2500.0));
    assert!(!out[1].fires_between(0.0, 999.0));
}

#[test]
fn node_tracks_before_kevt() {
    // 节点部带一条 KGTR（事件挂点也可以动）
    let mut node = Vec::new();
    put_name(&mut node, "SNDMove");
    put_i32(&mut node, 7);
    put_i32(&mut node, 1);
    put_u32(&mut node, 0);
    node.extend_from_slice(b"KGTR");
    put_u32(&mut node, 1);
    put_u32(&mut node, 0);
    put_i32(&mut node, -1);
    put_u32(&mut node, 0);
    for f in [1.0f32, 2.0, 3.0] {
        node.extend_from_slice(&f.to_le_bytes());
    }
    let mut out = Vec::new();
    put_u32(&mut out, (4 + node.len()) as u32);
    out.extend_from_slice(&node);
    out.extend_from_slice(b"KEVT");
    put_u32(&mut out, 1);
    put_i32(&mut out, 2); // 全局序列 2
    put_u32(&mut out, 900);
    let e = &parse(&out).unwrap()[0];
    assert_eq!(e.global_sequence, 2);
    assert_eq!(e.base.translation.keys.len(), 1);
    assert_eq!(e.frames, vec![900]);
}

#[test]
fn rejects_garbage_tail() {
    let mut payload = event("SNDX", &[100]);
    payload.extend_from_slice(&[0x11; 5]); // 走读推完应无残余
    assert!(parse(&payload).is_err());
}
