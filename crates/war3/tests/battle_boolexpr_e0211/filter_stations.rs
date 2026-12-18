//! U5（E-0211 增补Z C7／Z6——消费注记Z 未接项）：其余带 filter 的枚举 native 的
//! 臂内过滤式判定。任务书十站＋同体站（`GroupEnumUnitsInRangeOfLocCounted` 与
//! `GroupEnumUnitsInRangeCounted` 共用助手）＋同属 U5 类的 `ForceEnumPlayersCounted`。
//!
//! 口径（与 R99 已落的 `collections.rs` 四站同策——`product::c7_filter_in_arm_enum`）：
//! - 过滤式句柄经 is-a `bExp` 门：null／不可达／非 `bExp` 族＝**置空**（全过）；
//! - 无叶复合式＝臂内精确求值（`And(null,null)`＝假；`Not(And(null,null))`＝真）；
//! - 含叶＝须逐被枚举物压槽后同步调 JASS 过滤函数＝native 臂内同步嵌套 VM 调用
//!   （未接项 U1）＝结构化拒，拒锚＝各原生体地址（natives 注册表摘要机械解析）。
//!
//! 本文件全部经桥直调（无 VM 在场）——B 段嵌套通道落通后，无 VM 在场的直调仍
//! 保持该拒面（VM 在场路径的验收另见 `nested.rs`）。
#![allow(dead_code)]

use war3::jass::slot_kind;
use war3::script_runtime::stream_vm::{NativeBridge, NativeUnsupported, Slot};
use war3::script_runtime::tick_exec::{TickExecCore, PLAYER_HANDLE_BASE};
use war3::world_runtime::boolexpr::ExprNode;

use super::native_table_body;

/// 不可达 filter 句柄（非 `bExp` 族——is-a 门置空）。
const UNREACHABLE: i32 = 0x1234;
const HFOO: i32 = 0x6866_6f6f;
const HFOO_NAME: &str = "hfoo";
const ITEM_TYPE: i32 = 0x6b6e_6767; // 'king'

fn h(v: i32) -> Slot {
    Slot {
        kind: slot_kind::HANDLE,
        value: v,
    }
}

fn iv(v: i32) -> Slot {
    Slot {
        kind: slot_kind::INTEGER,
        value: v,
    }
}

fn rv(v: f32) -> Slot {
    Slot {
        kind: slot_kind::REAL,
        value: v.to_bits() as i32,
    }
}

fn ok(core: &mut TickExecCore, name: &str, args: &[Slot]) -> Slot {
    core.try_call(name, args)
        .unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn rejected(core: &mut TickExecCore, name: &str, args: &[Slot]) -> NativeUnsupported {
    core.try_call(name, args)
        .err()
        .unwrap_or_else(|| panic!("{name}: 含叶过滤式须结构化拒"))
}

/// 三枚过滤式：无叶假／无叶真／含叶（`Filter(function)` 同建 CFilterFunc 叶——Z5）。
#[derive(Clone, Copy)]
struct Filters {
    and0: i32,
    not_and0: i32,
    leaf: i32,
}

fn filters(core: &mut TickExecCore) -> Filters {
    let and0 = ok(core, "And", &[h(0), h(0)]).value;
    let not_and0 = ok(core, "Not", &[h(and0)]).value;
    let leaf = ok(
        core,
        "Filter",
        &[Slot {
            kind: slot_kind::CODE,
            value: 0x77,
        }],
    )
    .value;
    assert_eq!(
        core.host.boolexpr_node(leaf),
        Some(ExprNode::Filter { code: 0x77 })
    );
    Filters {
        and0,
        not_and0,
        leaf,
    }
}

fn unit(core: &mut TickExecCore, owner: i32, type_id: i32, x: f32, y: f32) -> i32 {
    ok(
        core,
        "CreateUnit",
        &[
            h(PLAYER_HANDLE_BASE + owner),
            iv(type_id),
            rv(x),
            rv(y),
            rv(0.0),
        ],
    )
    .value
}

fn group(core: &mut TickExecCore) -> i32 {
    ok(core, "CreateGroup", &[]).value
}

fn force(core: &mut TickExecCore) -> i32 {
    ok(core, "CreateForce", &[]).value
}

fn members(core: &TickExecCore, g: i32) -> Vec<i32> {
    core.groups()
        .get(&g)
        .map(|r| r.members.clone())
        .unwrap_or_default()
}

fn sorted(mut v: Vec<i32>) -> Vec<i32> {
    v.sort_unstable();
    v
}

fn filter_unit(core: &mut TickExecCore) -> i32 {
    ok(core, "GetFilterUnit", &[]).value
}

fn body(name: &str) -> u32 {
    native_table_body(super::natives_text(), name)
}

/// 含叶拒断言：拒名、拒锚（＝原生体）、拒因（`LEAF_NEEDS_VM`——含「boolexpr」与
/// 「未接项 U1」）。
fn assert_leaf_reject(core: &mut TickExecCore, name: &str, args: &[Slot]) {
    let e = rejected(core, name, args);
    assert_eq!(e.name, name);
    assert_eq!(e.anchor, body(name), "{name} 拒锚＝原生体");
    assert!(e.what.contains("boolexpr"), "{name}: {}", e.what);
    assert!(e.what.contains("U1"), "{name}: {}", e.what);
}

/// `GroupEnumUnitsSelected(group, player, filter)`（原生体 0x6f1e6bf0——Z6「原生
/// 内联同序（槽 7）」）：空过滤式全收；无叶假＝空组（重建）；无叶真＝全收；含叶＝
/// 结构化拒（拒位在外壳首位——组不动）。
#[test]
fn u5_selected_filter_in_arm() {
    let mut core = TickExecCore::new();
    let f = filters(&mut core);
    let u: Vec<i32> = (0..3)
        .map(|n| unit(&mut core, 0, HFOO, 10.0 * n as f32, 0.0))
        .collect();
    for &x in &u {
        // 可选旗注入＝SetSelectable 产品面（2026-12-18 承载域勘正，见
        // tick_exec::records::UnitRecord::flags_20）。
        core.set_unit_selectable(x, true);
        ok(&mut core, "SelectUnit", &[h(x), iv(1)]);
    }
    let p0 = PLAYER_HANDLE_BASE;
    let g = group(&mut core);
    ok(&mut core, "GroupEnumUnitsSelected", &[h(g), h(p0), h(0)]);
    let all = sorted(members(&core, g));
    assert_eq!(all, sorted(u.clone()), "null filter＝同步选表全收");
    for stale in [UNREACHABLE, f.not_and0] {
        ok(
            &mut core,
            "GroupEnumUnitsSelected",
            &[h(g), h(p0), h(stale)],
        );
        assert_eq!(
            sorted(members(&core, g)),
            all,
            "不可达／无叶真 filter {stale:#x} 全收"
        );
    }
    ok(
        &mut core,
        "GroupEnumUnitsSelected",
        &[h(g), h(p0), h(f.and0)],
    );
    assert!(members(&core, g).is_empty(), "无叶假 filter＝空组（重建）");
    ok(
        &mut core,
        "GroupEnumUnitsSelected",
        &[h(g), h(p0), h(f.not_and0)],
    );
    assert_leaf_reject(
        &mut core,
        "GroupEnumUnitsSelected",
        &[h(g), h(p0), h(f.leaf)],
    );
    assert_eq!(sorted(members(&core, g)), all, "含叶拒零副作用（组不动）");
    assert_eq!(filter_unit(&mut core), 0, "ctx 槽 7 无残留");
}

/// `GroupEnumUnitsInRect`／`GroupEnumUnitsInRectCounted`／`GroupEnumUnitsOfType`／
/// `GroupEnumUnitsOfTypeCounted`：空过滤式全收；无叶假＝空（重建站＝空组、计数站＝
/// 零新增）；含叶＝结构化拒，零副作用、ctx 槽 7 无残留。
#[test]
fn u5_group_rect_and_type_filters_in_arm() {
    let mut core = TickExecCore::new();
    let f = filters(&mut core);
    core.typed_unit_name_register(HFOO_NAME, HFOO);
    core.set_literal_strings(&["#null".to_string(), HFOO_NAME.to_string()]);
    let hfoo = unit(&mut core, 0, HFOO, 5.0, 5.0);
    let hfoo2 = unit(&mut core, 0, HFOO, 6.0, 6.0);
    let other = unit(&mut core, 0, 0x6866_6f62, 7.0, 7.0); // 同矩形、异型
    let outside = unit(&mut core, 0, HFOO, 500.0, 500.0);
    let rect = ok(&mut core, "Rect", &[rv(0.0), rv(0.0), rv(10.0), rv(10.0)]).value;
    let type_arg = Slot {
        kind: slot_kind::STRING,
        value: 1,
    };

    // ── GroupEnumUnitsInRect(group, rect, filter) ──
    let g = group(&mut core);
    ok(&mut core, "GroupEnumUnitsInRect", &[h(g), h(rect), h(0)]);
    let all = sorted(vec![hfoo, hfoo2, other]);
    assert_eq!(sorted(members(&core, g)), all);
    ok(
        &mut core,
        "GroupEnumUnitsInRect",
        &[h(g), h(rect), h(UNREACHABLE)],
    );
    assert_eq!(sorted(members(&core, g)), all, "不可达 filter＝置空全收");
    ok(
        &mut core,
        "GroupEnumUnitsInRect",
        &[h(g), h(rect), h(f.and0)],
    );
    assert!(members(&core, g).is_empty(), "无叶假＝空组（重建）");
    ok(
        &mut core,
        "GroupEnumUnitsInRect",
        &[h(g), h(rect), h(f.not_and0)],
    );
    assert_eq!(sorted(members(&core, g)), all, "无叶真＝全收");
    assert_leaf_reject(
        &mut core,
        "GroupEnumUnitsInRect",
        &[h(g), h(rect), h(f.leaf)],
    );
    assert_eq!(sorted(members(&core, g)), all, "含叶拒零副作用");
    assert_eq!(filter_unit(&mut core), 0, "ctx 槽 7 无残留");

    // ── GroupEnumUnitsInRectCounted(group, rect, filter, countLimit) ──
    let g = group(&mut core);
    ok(
        &mut core,
        "GroupEnumUnitsInRectCounted",
        &[h(g), h(rect), h(0), iv(2)],
    );
    let two = sorted(members(&core, g));
    assert_eq!(two.len(), 2, "计数站：上限 2");
    let g2 = group(&mut core);
    ok(
        &mut core,
        "GroupEnumUnitsInRectCounted",
        &[h(g2), h(rect), h(UNREACHABLE), iv(-1)],
    );
    assert_eq!(
        sorted(members(&core, g2)),
        all,
        "不可达 filter＝全收（不限）"
    );
    let g3 = group(&mut core);
    ok(
        &mut core,
        "GroupEnumUnitsInRectCounted",
        &[h(g3), h(rect), h(f.and0), iv(-1)],
    );
    assert!(members(&core, g3).is_empty(), "无叶假＝零新增");
    let g4 = group(&mut core);
    ok(
        &mut core,
        "GroupEnumUnitsInRectCounted",
        &[h(g4), h(rect), h(f.not_and0), iv(-1)],
    );
    assert_eq!(sorted(members(&core, g4)), all, "无叶真＝全收");
    let before = sorted(members(&core, g4));
    assert_leaf_reject(
        &mut core,
        "GroupEnumUnitsInRectCounted",
        &[h(g4), h(rect), h(f.leaf), iv(1)],
    );
    assert_eq!(sorted(members(&core, g4)), before, "含叶拒零副作用");
    assert_eq!(filter_unit(&mut core), 0, "ctx 槽 7 无残留（拒前已弹）");

    // ── GroupEnumUnitsOfType(group, typeName, filter) ──
    let g = group(&mut core);
    ok(&mut core, "GroupEnumUnitsOfType", &[h(g), type_arg, h(0)]);
    let typed = sorted(vec![hfoo, hfoo2, outside]);
    assert_eq!(sorted(members(&core, g)), typed);
    ok(
        &mut core,
        "GroupEnumUnitsOfType",
        &[h(g), type_arg, h(UNREACHABLE)],
    );
    assert_eq!(sorted(members(&core, g)), typed, "不可达 filter＝置空全收");
    ok(
        &mut core,
        "GroupEnumUnitsOfType",
        &[h(g), type_arg, h(f.and0)],
    );
    assert!(members(&core, g).is_empty(), "无叶假＝空组");
    ok(
        &mut core,
        "GroupEnumUnitsOfType",
        &[h(g), type_arg, h(f.not_and0)],
    );
    assert_eq!(sorted(members(&core, g)), typed, "无叶真＝全收");
    assert_leaf_reject(
        &mut core,
        "GroupEnumUnitsOfType",
        &[h(g), type_arg, h(f.leaf)],
    );
    assert_eq!(sorted(members(&core, g)), typed, "含叶拒零副作用");

    // ── GroupEnumUnitsOfTypeCounted(group, typeName, filter, countLimit) ──
    let g = group(&mut core);
    ok(
        &mut core,
        "GroupEnumUnitsOfTypeCounted",
        &[h(g), type_arg, h(0), iv(1)],
    );
    assert_eq!(members(&core, g).len(), 1);
    let g2 = group(&mut core);
    ok(
        &mut core,
        "GroupEnumUnitsOfTypeCounted",
        &[h(g2), type_arg, h(UNREACHABLE), iv(-1)],
    );
    assert_eq!(sorted(members(&core, g2)), typed);
    let g3 = group(&mut core);
    ok(
        &mut core,
        "GroupEnumUnitsOfTypeCounted",
        &[h(g3), type_arg, h(f.and0), iv(-1)],
    );
    assert!(members(&core, g3).is_empty(), "无叶假＝零新增");
    let g4 = group(&mut core);
    ok(
        &mut core,
        "GroupEnumUnitsOfTypeCounted",
        &[h(g4), type_arg, h(f.not_and0), iv(2)],
    );
    assert_eq!(members(&core, g4).len(), 2);
    assert_leaf_reject(
        &mut core,
        "GroupEnumUnitsOfTypeCounted",
        &[h(g4), type_arg, h(f.leaf), iv(-1)],
    );
    assert_eq!(members(&core, g4).len(), 2, "含叶拒零副作用");
    assert_eq!(filter_unit(&mut core), 0);
}

/// `GroupEnumUnitsInRangeCounted`／`GroupEnumUnitsInRangeOfLocCounted`（共用
/// `enum_units_in_range_counted`→`apply_counted_enum`——任务书未列的同体站）：同
/// 计数站口径。
#[test]
fn u5_group_range_counted_filters_in_arm() {
    let mut core = TickExecCore::new();
    let f = filters(&mut core);
    let units: Vec<i32> = (0..3)
        .map(|n| unit(&mut core, 0, HFOO, 20.0 * n as f32, 0.0))
        .collect();
    let far = unit(&mut core, 0, HFOO, 900.0, 0.0);
    let loc = ok(&mut core, "Location", &[rv(0.0), rv(0.0)]).value;
    let near = sorted(units.clone());
    assert!(!near.contains(&far));
    for (name, mid) in [
        (
            "GroupEnumUnitsInRangeCounted",
            vec![rv(0.0), rv(0.0), rv(100.0)],
        ),
        ("GroupEnumUnitsInRangeOfLocCounted", vec![h(loc), rv(100.0)]),
    ] {
        let run = |core: &mut TickExecCore, g: i32, filter: i32, limit: i32| {
            let mut args = vec![h(g)];
            args.extend(mid.iter().cloned());
            args.push(h(filter));
            args.push(iv(limit));
            ok(core, name, &args)
        };
        let g = group(&mut core);
        run(&mut core, g, 0, -1);
        assert_eq!(sorted(members(&core, g)), near, "{name}: null filter 全收");
        let g2 = group(&mut core);
        run(&mut core, g2, UNREACHABLE, -1);
        assert_eq!(
            sorted(members(&core, g2)),
            near,
            "{name}: 不可达 filter 全收"
        );
        let g3 = group(&mut core);
        run(&mut core, g3, f.and0, -1);
        assert!(members(&core, g3).is_empty(), "{name}: 无叶假＝零新增");
        let g4 = group(&mut core);
        run(&mut core, g4, f.not_and0, -1);
        assert_eq!(sorted(members(&core, g4)), near, "{name}: 无叶真＝全收");
        let g5 = group(&mut core);
        let mut args = vec![h(g5)];
        args.extend(mid.iter().cloned());
        args.push(h(f.leaf));
        args.push(iv(1));
        assert_leaf_reject(&mut core, name, &args);
        assert!(members(&core, g5).is_empty(), "{name}: 含叶拒零副作用");
        assert_eq!(filter_unit(&mut core), 0, "{name}: ctx 槽 7 无残留");
    }
}

/// `ForceEnumAllies`／`ForceEnumEnemies`（外壳三步＋核 0x6f211290——E-0328 Q2）与
/// `ForceEnumPlayersCounted`（同核——E-0327 A9）：空过滤式同 null；无叶假＝掩码 0／
/// 计数 0；无叶真＝同 null；含叶＝结构化拒、掩码不动（零副作用）。
#[test]
fn u5_force_enum_filters_in_arm() {
    let mut core = TickExecCore::new();
    let f = filters(&mut core);
    for slot in [0, 1, 2, 12] {
        core.map_host_mut().slot_states.insert(slot, 1);
    }
    let p0 = PLAYER_HANDLE_BASE;
    // (掩码, [force+0x40] 计数)——掩码经 IsPlayerInForce 逐槽读回。
    let mask = |core: &mut TickExecCore, g: i32| -> (u32, u32) {
        let mut mask = 0u32;
        for cand in 0..16 {
            if ok(core, "IsPlayerInForce", &[h(p0 + cand), h(g)]).value != 0 {
                mask |= 1 << cand;
            }
        }
        (
            mask,
            core.player_trig_geom()
                .players
                .force_counts
                .get(&g)
                .copied()
                .unwrap_or(0),
        )
    };
    for name in ["ForceEnumAllies", "ForceEnumEnemies"] {
        // 基线取自 null filter 的实跑（联盟图不在本测面——只比「同 null」）。
        let g = force(&mut core);
        ok(&mut core, name, &[h(g), h(0), h(p0)]);
        let baseline = mask(&mut core, g);
        ok(&mut core, name, &[h(g), h(UNREACHABLE), h(p0)]);
        assert_eq!(mask(&mut core, g), baseline, "{name}: 不可达 filter＝置空");
        ok(&mut core, name, &[h(g), h(f.not_and0), h(p0)]);
        assert_eq!(mask(&mut core, g), baseline, "{name}: 无叶真＝同 null");
        ok(&mut core, name, &[h(g), h(f.and0), h(p0)]);
        assert_eq!(mask(&mut core, g), (0, 0), "{name}: 无叶假＝掩码 0／计数 0");
        ok(&mut core, name, &[h(g), h(0), h(p0)]);
        let before = mask(&mut core, g);
        assert_leaf_reject(&mut core, name, &[h(g), h(f.leaf), h(p0)]);
        assert_eq!(mask(&mut core, g), before, "{name}: 含叶拒零副作用");
    }

    // ForceEnumPlayersCounted(force, filter, countLimit)：12 槽上界（槽 12 排除）＋
    // 无符号比较（-1＝不限；E-0327 A9）。
    let g = force(&mut core);
    ok(&mut core, "ForceEnumPlayersCounted", &[h(g), h(0), iv(-1)]);
    assert_eq!(mask(&mut core, g), (0b0111, 3), "null filter（槽 12 排除）");
    ok(
        &mut core,
        "ForceEnumPlayersCounted",
        &[h(g), h(UNREACHABLE), iv(-1)],
    );
    assert_eq!(mask(&mut core, g), (0b0111, 3), "不可达 filter＝置空");
    ok(
        &mut core,
        "ForceEnumPlayersCounted",
        &[h(g), h(f.not_and0), iv(2)],
    );
    assert_eq!(mask(&mut core, g), (0b0011, 2), "无叶真＝同 null（上限 2）");
    ok(
        &mut core,
        "ForceEnumPlayersCounted",
        &[h(g), h(f.and0), iv(-1)],
    );
    assert_eq!(mask(&mut core, g), (0, 0), "无叶假＝掩码 0／计数 0");
    ok(&mut core, "ForceEnumPlayersCounted", &[h(g), h(0), iv(-1)]);
    let before = mask(&mut core, g);
    assert_leaf_reject(
        &mut core,
        "ForceEnumPlayersCounted",
        &[h(g), h(f.leaf), iv(2)],
    );
    assert_eq!(mask(&mut core, g), before, "含叶拒零副作用");
}

/// `EnumItemsInRect`／`EnumDestructablesInRect`（计划登记站——桥侧无排空方）：空
/// 过滤式（含不可达）照常登记计划；含叶＝**仅在引擎会实际调 filter 时**结构化拒
/// （rect 门后、快照非空）——零副作用、不登记计划；nil rect／空快照＝引擎零 filter
/// 调用，照常登记。
#[test]
fn u5_item_and_destructable_rect_filters_in_arm() {
    let mut core = TickExecCore::new();
    let f = filters(&mut core);
    let rect = ok(&mut core, "Rect", &[rv(0.0), rv(0.0), rv(10.0), rv(10.0)]).value;
    let empty = ok(
        &mut core,
        "Rect",
        &[rv(300.0), rv(300.0), rv(400.0), rv(400.0)],
    )
    .value;

    // ── EnumItemsInRect(rect, filter, action) ──
    let i1 = ok(&mut core, "CreateItem", &[iv(ITEM_TYPE), rv(1.0), rv(1.0)]).value;
    let i2 = ok(&mut core, "CreateItem", &[iv(ITEM_TYPE), rv(2.0), rv(2.0)]).value;
    let item_plans = |core: &TickExecCore| core.domain_tables_ref().item_enum.enum_plans.clone();
    ok(&mut core, "EnumItemsInRect", &[h(rect), h(0), iv(1)]);
    let plans = item_plans(&core);
    let mut want = vec![i1, i2];
    want.sort();
    assert_eq!(plans.len(), 1);
    let mut got = plans[0].snapshot.clone();
    got.sort();
    assert_eq!(got, want, "null filter 照常登记");
    for stale in [UNREACHABLE, f.and0, f.not_and0] {
        let before = item_plans(&core).len();
        ok(&mut core, "EnumItemsInRect", &[h(rect), h(stale), iv(1)]);
        assert_eq!(
            item_plans(&core).len(),
            before + 1,
            "filter {stale:#x} 照常登记"
        );
    }
    let before = item_plans(&core).len();
    ok(&mut core, "EnumItemsInRect", &[h(0), h(f.leaf), iv(1)]);
    assert_eq!(
        item_plans(&core).len(),
        before,
        "nil rect＝无动作（零 filter 调用）"
    );
    ok(&mut core, "EnumItemsInRect", &[h(empty), h(f.leaf), iv(1)]);
    assert_eq!(
        item_plans(&core).len(),
        before + 1,
        "空快照＝零 filter 调用，照常登记"
    );
    assert_leaf_reject(&mut core, "EnumItemsInRect", &[h(rect), h(f.leaf), iv(1)]);
    assert_eq!(
        item_plans(&core).len(),
        before + 1,
        "含叶拒零副作用（不登记计划）"
    );
    assert_eq!(filter_item(&mut core), 0, "槽 0xe 无残留");

    // ── EnumDestructablesInRect(rect, filter, action) ──
    let ltlt = 0x6c74_6c74i32; // 'ltlt'
    let d1 = ok(
        &mut core,
        "CreateDeadDestructableZ",
        &[iv(ltlt), rv(3.0), rv(3.0), rv(0.0), rv(0.0), rv(1.0), iv(0)],
    )
    .value;
    let d2 = ok(
        &mut core,
        "CreateDeadDestructableZ",
        &[iv(ltlt), rv(4.0), rv(4.0), rv(0.0), rv(0.0), rv(1.0), iv(0)],
    )
    .value;
    let dest_plans = |core: &TickExecCore| {
        core.doodad_audio()
            .events
            .enum_plans
            .iter()
            .map(|p| (p.filter, p.snapshot.clone()))
            .collect::<Vec<_>>()
    };
    ok(
        &mut core,
        "EnumDestructablesInRect",
        &[h(rect), h(0), iv(1)],
    );
    let plans = dest_plans(&core);
    assert_eq!(plans.len(), 1);
    let mut got = plans[0].1.clone();
    got.sort();
    let mut want = vec![d1, d2];
    want.sort();
    assert_eq!(got, want, "null filter 照常登记");
    for stale in [UNREACHABLE, f.and0, f.not_and0] {
        let before = dest_plans(&core).len();
        ok(
            &mut core,
            "EnumDestructablesInRect",
            &[h(rect), h(stale), iv(1)],
        );
        assert_eq!(
            dest_plans(&core).len(),
            before + 1,
            "filter {stale:#x} 照常登记"
        );
    }
    let before = dest_plans(&core).len();
    ok(
        &mut core,
        "EnumDestructablesInRect",
        &[h(0), h(f.leaf), iv(1)],
    );
    assert_eq!(dest_plans(&core).len(), before, "nil rect＝无动作");
    assert_leaf_reject(
        &mut core,
        "EnumDestructablesInRect",
        &[h(rect), h(f.leaf), iv(1)],
    );
    assert_eq!(dest_plans(&core).len(), before, "含叶拒零副作用");
    assert_eq!(filter_destructable(&mut core), 0, "槽 9 无残留");
}

fn filter_item(core: &mut TickExecCore) -> i32 {
    ok(core, "GetFilterItem", &[]).value
}

fn filter_destructable(core: &mut TickExecCore) -> i32 {
    ok(core, "GetFilterDestructable", &[]).value
}
