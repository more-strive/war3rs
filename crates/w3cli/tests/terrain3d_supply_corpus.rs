//! W7 GPU 3D 地形供给的真档语料锁（`watch --art+--map` 宿主半边）。
//!
//! 真安装/真图缺席即跳过（`watch_models_probe.rs` 同款纪律）。锁四件事：
//! 全链素材成规模装载（地表/水面/岸浪/圆影）、DotA 5198 条 doo 装出的
//! 摆放量级、崖面全 tile 可解开地面抑制（S6 崖面刀同图同判）、以及
//! 崖面实例确实折进 props 通道（yaw −90° + 无圆影的印记）。

// watch_terrain3d 是 window 特性门后模块（lib.rs cfg 门）——本测试随门：
// 默认档不编（file_size_limit/clippy --workspace 默认特性面零涉入），
// window 档（w7_gates.sh 第 4 步实窗链）才真跑
#![cfg(feature = "window")]

use std::f32::consts::FRAC_PI_2;
use std::path::Path;

#[test]
fn terrain3d_supply_from_real_install() {
    let game = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    let map = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/DotA v6.83d.w3x");
    if !game.is_dir() || !map.is_file() {
        eprintln!("跳过：缺少 {} 或 {}", game.display(), map.display());
        return;
    }
    let s = w3cli::watch_terrain3d::supply(&game, &map).expect("供给装配");

    // 地表贴图：真安装应大半有图（缺图槽回退程序配色是逐槽降级）
    assert!(s.tiles.is_some(), "TileArt 恒在场（缺图槽内记）");

    // 水面：帧序列（DotA 水面动画）应装载且多帧
    let water = s.water.as_ref().expect("DotA 应有真贴图水面");
    assert!(water.frame_count() > 1, "水面帧序列应多帧");

    // 岸浪：三型模型 + 水陆边界段成规模
    let shore = s.shore.as_ref().expect("DotA 应有岸浪");
    assert_eq!(shore.model_count(), 3, "岸浪三型（浅/深/浪花）");
    assert!(!shore.segments().is_empty(), "水陆边界应出段");

    // 圆影贴图：真安装恒可解
    assert!(s.shadow.is_some(), "Shadow.blp 应可解");

    // 装饰物：5198 条 doo（隐形/缺模型小头扣掉）后的量级；模型去重成表
    assert!(
        s.instances.len() >= 3000,
        "DotA 装饰物摆放应上千，实际 {}",
        s.instances.len()
    );
    assert!(
        s.props.len() >= 80,
        "去重模型应上八十种，实际 {}",
        s.props.len()
    );
    // 少数供给模型是粒子/特效模型，合法地没有 geoset；GPU 批次会按
    // `props_to_meshes` 的同一规则跳过它们。只锁定真几何模型确实成规模，
    // 避免把合法的粒子模型误判成装载失败。
    let geometric = s.props.iter().filter(|m| !m.mdx.geosets.is_empty()).count();
    assert!(geometric >= 80, "供给模型应带成规模几何，实际 {geometric}");

    // 崖面：全 tile 可解才开地面抑制（宁缺毋滥的 S6 同判——DotA 全可解）
    assert!(s.cliffs, "DotA 崖面应全 tile 可解并开地面抑制");
    let cliffs = s
        .instances
        .iter()
        // 崖面印记：yaw −90°（HiveWE cliff.vert 换轴）且无圆影
        .filter(|i| i.shadow.is_none() && (i.place.yaw + FRAC_PI_2).abs() < 1e-4)
        .count();
    assert!(
        cliffs >= 1500,
        "崖面实例应折进 props 通道（≥1500 tile），实际 {cliffs}"
    );
}
