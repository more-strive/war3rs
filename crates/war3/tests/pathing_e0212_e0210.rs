//! P2 寻路/地形阻挡数据模型刀面集成测试（2026-11-16；纯消费零新取证）。
//!
//! 证据（在库）：
//! - E-0212 刀15/事实D：w3e v11 tile 7B 逐位 + `w×h` 域；`war3map.wpm`
//!   `MP3W` 头（@8/@12 raw，数据自 @16 语义 UNPROVEN）；
//! - E-0210 表1/表3：移动命令子码 0x10/0x11 与载荷序（载荷业务语义 UNPROVEN）；
//! - E-0231：`unit-movement`/`pathing`=Unsupported（零执行）。
//!
//! **边界声明**：本套件证明「真档数据 → 阻挡网格 raw 投影 → 固定坐标查询
//! 可重复 + 失败/不可达/边界结构化登记 + 命令只回执不执行」。
//! 不宣称可寻路：路径结果恒 Pending，不实现 A*/速度/碰撞半径/目标吸附。
//!
//! 语料门：war3.mpq（Booty Bay 真档）缺失即 panic（基准必在）。

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use war3::mapload::{self, parse_w3e_terrain};
use war3::mpq::{Archive, CryptTable};
use war3::world_order::UnitOrder;
use war3::world_runtime::pathing::{
    BlockingGrid, PathFailure, PathPlanner, PathQuery, PathResult, TileCoord,
};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// war3.mpq 档内 (2)BootyBay.w3m → 临时档 → MapArchive → war3map.w3e + war3map.wpm。
fn booty_map_bytes() -> (Vec<u8>, Vec<u8>) {
    let src = Path::new(CORPUS).join("war3.mpq");
    assert!(src.exists(), "缺基准语料 war3.mpq");
    let mut archive = Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = std::env::temp_dir().join(format!("pathing_e0212_booty_{seq}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    let mut map = mapload::MapArchive::open(&tmp).expect("BootyBay 开档失败");
    let w3e = map.read(b"war3map.w3e").expect("w3e 提取失败");
    let wpm = map.read(b"war3map.wpm").expect("wpm 提取失败");
    drop(map);
    let _ = std::fs::remove_file(&tmp);
    (w3e, wpm)
}

#[test]
fn booty_bay_grid_is_raw_projection_of_evidenced_w3e() {
    let (w3e_bytes, wpm_bytes) = booty_map_bytes();
    let terrain = parse_w3e_terrain(&w3e_bytes).expect("w3e 引擎读法");
    assert_eq!(terrain.version, 11);
    assert_eq!((terrain.width, terrain.height), (193, 97));
    assert!(terrain.v11_size_equation());

    let mut grid = BlockingGrid::from_w3e(&terrain);
    assert_eq!(grid.width, 193);
    assert_eq!(grid.height, 97);
    assert_eq!((grid.engine_width, grid.engine_height), (192, 96));
    assert_eq!(grid.sources.w3e_tiles, Some(193 * 97));
    assert!(grid.tile_count_consistent());

    // wpm 只绑定 raw 头，不解码数据（E-0212 事实D：@8/@12={768,384}）。
    let header =
        war3::world_runtime::pathing::wpm_header_from_bytes(&wpm_bytes).expect("MP3W 头可解析");
    assert_eq!(header.unk04, 0);
    assert_eq!((header.field08, header.field12), (768, 384));
    grid.with_wpm(header);
    assert_eq!(grid.sources.wpm_header, Some(header));

    // 对象放置只计静态数（非可操作单位；不参与查询）。
    grid.with_object_placements(17);
    assert_eq!(grid.sources.object_placements, 17);
}

#[test]
fn fixed_coordinate_queries_are_repeatable() {
    let (w3e_bytes, _) = booty_map_bytes();
    let terrain = parse_w3e_terrain(&w3e_bytes).expect("w3e 引擎读法");
    let mut planner = PathPlanner::new(Some(BlockingGrid::from_w3e(&terrain)));

    // 固定地图坐标（列,行）覆盖四角/中心/相邻格——全部在 [0,193)×[0,97)。
    let fixed = [
        PathQuery::new(TileCoord::new(0, 0), TileCoord::new(192, 96)),
        PathQuery::new(TileCoord::new(96, 48), TileCoord::new(96, 49)),
        PathQuery::new(TileCoord::new(192, 0), TileCoord::new(0, 96)),
    ];
    for &q in &fixed {
        let first = planner.query(q);
        let second = planner.query(q);
        assert_eq!(first, second, "固定坐标查询必须可重复：{q:?}");
        assert_eq!(
            first,
            PathResult::Pending(PathFailure::TargetUnreachableUndetermined)
        );
    }
    // 台账按调用序追加，序号单调，无结果改写。
    let records = planner.journal().records();
    assert_eq!(records.len(), 6);
    for (i, rec) in records.iter().enumerate() {
        assert_eq!(rec.seq, i as u64 + 1);
        assert_eq!(rec.query, fixed[i / 2]);
    }
}

#[test]
fn boundary_and_unreachable_cases_are_registered() {
    let (w3e_bytes, _) = booty_map_bytes();
    let terrain = parse_w3e_terrain(&w3e_bytes).expect("w3e 引擎读法");
    let mut planner = PathPlanner::new(Some(BlockingGrid::from_w3e(&terrain)));

    let cases = [
        (
            PathQuery::new(TileCoord::new(193, 0), TileCoord::new(0, 0)),
            "start_outside_domain",
        ),
        (
            PathQuery::new(TileCoord::new(0, 0), TileCoord::new(0, 97)),
            "target_outside_domain",
        ),
        (
            PathQuery::new(TileCoord::new(42, 42), TileCoord::new(42, 42)),
            "degenerate_same_cell",
        ),
        (
            PathQuery::new(TileCoord::new(1, 1), TileCoord::new(191, 95)),
            "target_unreachable_undetermined",
        ),
    ];
    for (q, code) in cases {
        assert_eq!(planner.query(q).failure().code(), code);
    }

    // 无网格地形缺档面。
    let mut absent = PathPlanner::new(None);
    assert_eq!(
        absent
            .query(PathQuery::new(TileCoord::new(0, 0), TileCoord::new(1, 1)))
            .failure(),
        PathFailure::NoGrid
    );

    // 目标点修正：不吸附，返回请求坐标本身。
    let corr = planner.correct_target(TileCoord::new(999, 999));
    assert_eq!(corr.requested, corr.returned);
    assert_eq!(corr.failure, PathFailure::TargetCorrectionUnproven);
}

#[test]
fn move_orders_yield_receipts_without_execution() {
    let mut planner = PathPlanner::new(None);
    let basic = UnitOrder::Basic {
        a: 1,
        b: 2,
        c: 3,
        d: 4,
    };
    let target = UnitOrder::TargetPoint { x: 1.5, y: -2.25 };

    let r1 = planner.plan_move_order(&basic);
    assert_eq!(r1.subcode, 0x10);
    assert_eq!(r1.code, 0x000a_0010);
    assert_eq!(r1.name, "UnitOrderBasic");
    assert_eq!(
        r1.result,
        PathResult::Pending(PathFailure::UnitOrderPayloadUnproven)
    );

    let r2 = planner.plan_move_order(&target);
    assert_eq!(r2.subcode, 0x11);
    assert_eq!(r2.code, 0x000a_0011);
    assert_eq!(r2.name, "UnitOrderTargetPoint");
    assert_eq!(
        r2.result,
        PathResult::Pending(PathFailure::TargetCorrectionUnproven)
    );

    // 回执只写台账（2 条），不产生路径点、不改网格。
    assert!(planner.grid().is_none());
    assert_eq!(planner.journal().len(), 2);
}

#[test]
fn journal_cap_is_bounded_and_monotonic() {
    let planner = PathPlanner::new(Some(BlockingGrid {
        width: 4,
        height: 4,
        engine_width: 3,
        engine_height: 3,
        sources: Default::default(),
    }))
    .with_journal_cap(3);
    let mut planner = planner;
    let q = PathQuery::new(TileCoord::new(0, 0), TileCoord::new(1, 1));
    for _ in 0..5 {
        planner.query(q);
    }
    assert_eq!(planner.journal().len(), 3);
    assert_eq!(planner.journal().dropped(), 2);
    let seqs: Vec<u64> = planner.journal().records().iter().map(|r| r.seq).collect();
    assert_eq!(seqs, vec![3, 4, 5]);
}

/// 路径查找的公开入口存在性锚（防回归把模块从 world_runtime 移出）。
#[test]
fn pathing_is_a_world_runtime_submodule() {
    let p = PathPlanner::new(None);
    let _: Option<&BlockingGrid> = p.grid();
    let _: &[&str] = war3::world_runtime::pathing::PATHING_PENDING;
}
