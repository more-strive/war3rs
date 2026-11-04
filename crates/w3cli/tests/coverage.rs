//! coverage 报告机制的真图验证（M4 验收：覆盖率报告以 6.83d 为基准）。
//!
//! 桩/真三分类由 w3jassvm::Interp 记账（真实现走域分发 touch、分配桩/
//! 零值桩落 NativeTable 桩册）。本测试用真图跑 config+main+模式注入+泵
//! 到首波后，验证剖面口径自洽且分类符合已知事实——分类错一档，选刀
//! 依据就指错一个方向。缺地图/游戏目录 → 跳过（同 dota_map.rs 惯例）。

use w3mpq::{Archive, VirtualFileSystem as _};

const MAP: &str = "../../testdata/DotA v6.83d.w3x";
const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";

/// e2e 同构装载（与 dota_map.rs::load_bridged_game 同链路；泄漏式 'static）
fn bridged() -> Option<w3bridge::ScriptedGame<'static>> {
    let arc = Archive::open(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(MAP)).ok()?;
    let d = arc.read_file("scripts\\war3map.j").ok()?;
    let game = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(GAME);
    let war3 = Archive::open(game.join("war3.mpq")).ok()?;
    let read_effective = |name: &str| -> Option<Vec<u8>> {
        for m in ["War3Patch.mpq", "war3xlocal.mpq", "war3x.mpq"] {
            if let Ok(a) = Archive::open(game.join(m)) {
                if let Ok(d) = a.read(name) {
                    return Some(d);
                }
            }
        }
        war3.read(name).ok()
    };
    let mut unit = Vec::new();
    for pn in ["Scripts\\common.j", "Scripts\\Blizzard.j"] {
        let d = read_effective(pn)?;
        unit.push(w3jass::parse(&String::from_utf8(d).ok()?).ok()?);
    }
    unit.push(w3jass::parse(&String::from_utf8(d).ok()?).ok()?);
    let units: &'static [w3jass::Program] = Box::leak(Box::new(unit));
    let (map, _report) = w3map::Map::load(&arc).ok()?;
    let arena = map
        .walkable_grid()
        .map_or(w3sim::Arena::from_cells(64, 64, vec![1; 64 * 64]), |g| {
            w3sim::Arena::from_cells_with_origin(g.width, g.height, g.cells, g.left, g.bottom)
        });
    let world = w3sim::World::empty(arena);
    let mut vm = w3jassvm::Interp::with_fuel(4_000_000_000);
    vm.load(units);
    vm.init_globals().ok()?;
    let data = w3objdata::GameData::open(&game)
        .unwrap()
        .unit_catalog(map.objects.units.as_ref())
        .unwrap();
    Some(w3bridge::ScriptedGame::with_unit_data(
        vm,
        world,
        Some(map.terrain),
        data,
    ))
}

/// 真图剖面：init + 模式选择 + 出兵首波三个行为段后，
/// 真实现大头在册、已知桩落桩册、口径自洽
#[test]
fn dota_native_coverage_profile() {
    let Some(mut g) = bridged() else {
        eprintln!("跳过：缺少 {MAP} 或 {GAME}");
        return;
    };
    g.call("config").expect("执行 config");
    g.call("main").expect("执行 main");
    for _ in 0..2 {
        g.step().expect("聊天触发器注册预热");
    }
    let before_mode = g.vm().sim_bridged_units();
    // 逐槽注入（GetPlayerSlotState 桩免疫，同 e2e），泵到首波后（165s > 151s GameStart）
    for slot in 0..=11u8 {
        g.chat(slot, "-ap")
            .unwrap_or_else(|e| panic!("槽 {slot} 注入失败：{e:?}"));
    }
    assert!(
        g.vm().sim_bridged_units() > before_mode,
        "模式指令必须真正创建英雄选择圈"
    );
    for i in 0..3300 {
        g.step()
            .unwrap_or_else(|e| panic!("泵第 {i} tick 失败：{e:?}"));
    }

    let it = g.vm();
    let total = it.native_call_total();
    let stubs = it.stub_natives();
    let stub_calls: u64 = stubs.iter().map(|(_, c)| c).sum();
    let distinct = it.top_natives(usize::MAX).len();

    // 量级与自洽：真图三个行为段的调用远不止万级；桩调用是总量的子集
    assert!(total > 10_000, "调用总量级异常: {total}");
    assert!(stub_calls <= total, "桩调用 {stub_calls} 超总量 {total}");
    assert!(
        distinct >= stubs.len(),
        "不同名 {distinct} 少于桩名 {}",
        stubs.len()
    );
    assert!(total - stub_calls > 0, "真实现侧不应为空");

    // 命令族 2.3 已接（v1 四字符串变体）：IssuePointOrderLoc 走 sim 域真实现，
    // **不得**再落桩册；ById/Instant/Build 变体仍留桩（v1 范围外，诚实记账）。
    // 对照锚：UnitItemInSlot（物品域 3.4 未接，本窗口稳定在册）
    let names: Vec<&str> = stubs.iter().map(|(n, _)| n.as_str()).collect();
    for real in ["IssuePointOrderLoc", "IssuePointOrder", "IssueTargetOrder"] {
        assert!(
            !names.contains(&real),
            "{real} 已是 sim 域真实现，不应落桩册"
        );
    }
    assert!(
        !names.contains(&"GetPlayerId"),
        "2.6 已接（VM 半边）：GetPlayerId 是 players 域真实现，不应落桩册；\
         实际桩册头: {:?}",
        &names[..names.len().min(10)]
    );
    // 已知真实现（域分发，不进桩册）：转换/字符串三件套/RNG/单位创建
    for real in ["I2S", "StringLength", "GetRandomInt", "CreateUnitAtLoc"] {
        assert!(!names.contains(&real), "{real} 是真实现，不应落桩册");
    }
    // 桩册按次数降序（报告的排序契约）
    let counts: Vec<u64> = stubs.iter().map(|(_, c)| *c).collect();
    let mut sorted = counts.clone();
    sorted.sort_by(|a, b| b.cmp(a));
    assert_eq!(counts, sorted, "桩册应按调用次数降序");
}
