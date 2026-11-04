
/// DoD 终局链 v1：古树白名单分流——etol/unpl 以 Kind::Ancient 落世界
/// （winner 判胜拍可达）；普通单位仍 Script
#[test]
fn ancient_rawcodes_spawn_as_ancient_kind() {
    use w3sim::Kind;
    let mut b = backend_fixture();
    let etol = i32::from(u32::from_be_bytes(*b"etol"));
    let hfoo = i32::from(u32::from_be_bytes(*b"hfoo"));
    let a = b.spawn_unit(0, etol, 100.0, 100.0, 0.0);
    let s = b.spawn_unit(1, hfoo, 200.0, 100.0, 0.0);
    let w = b.world();
    assert_eq!(w.entity(a).unwrap().kind, Kind::Ancient, "etol → Ancient");
    assert_eq!(w.entity(s).unwrap().kind, Kind::Script, "普通单位仍 Script");
    // 白名单外无 Ancient：winner 不会被普通单位死亡误触
    assert!(w.winner.is_none());
}
