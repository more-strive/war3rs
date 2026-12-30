//! E-0318 单位状态与属性 native 族 140 名契约 U1–U8 验收套件
//! （2026-12-02 U2-W 纯消费写码窗；零 REA job、零 War3.exe 启动/attach）。
//!
//! 覆盖：
//! - E0：静态/真字节摘要及双探针 LF SHA-256 钉值、99/99 与 111/111 自检行、140 名有序表 sha1
//!   `8b8277e1…`、`name=fn` sha1 `ab920990…`、`NATIVE_TABLE` 三方互证、Q2..Q6 分桶计数、11 个 tag 体；
//! - T01–T27：全部 27 组真字节向量逐项对拍（含位置三通道分叉 T01–T04、K-2 `0x0000FFFF`、T09 11/12/13 拒、
//!   T10 `-1→100`、T21 睡眠三分支、T22 九实参栈序、T24 邻接计时生命）；
//! - U1–U8 端到端桥面：140 名 JASS 桥全覆、`UnitResetCooldown` 保留 E-0310 消费面、`RestoreUnit` 复用 G2-W
//!   `GameCache`、伤害入口 U5、商店/单位池 U6、归属/同盟/组枚举 U7、19 名事件泵 U8。

mod common;

use std::collections::BTreeSet;
use std::path::Path;

use war3::jass::{slot_kind, NATIVE_TABLE};
use war3::mapload::sha1;
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::{TickExecCore, PLAYER_HANDLE_BASE};
use war3::world_runtime::item::inventory::AbilityInventory;
use war3::world_runtime::terrain_widget::widget::{WidgetKind, WidgetRecord};
use war3::world_runtime::unit_attrs::{
    appearance, movement, pool_events, predicates, state, unit_attrs_va, unit_field_bits,
    unit_flags_5c, UnitAttrBucket, UnitAttrState, UnitBoundaryEvent, UnitTypeDataFace, DEG2RAD,
    FLY_HEIGHT_CLAMP_MIN, RAD2DEG, UNIT_ATTRS_NAMES_SHA1, UNIT_ATTRS_NATIVES, UNIT_ATTRS_VA_SHA1,
};

const SHA_STATIC_SUMMARY: &str = "6ced7953e57a96ca58ba20bc439e29d043ded7914181eb5de83c6835023749cb";
const SHA_UEMU_SUMMARY: &str = "9a62eb79aa3d0b5c32e60bcf2d22bad455c8ada9a9c4e21b5c1a4e9824145daa";
const SHA_STATIC_PROBE: &str = "3504ca4044e16f6649569a9e38048279e68ed1cc106bfce5c891e2661836dfeb";
const SHA_UEMU_PROBE: &str = "2b0bf1e5bf61d9649f0a2fab94eab791a2fc99eaad20c02a605aa62c70ab2030";
const UEMU_PAYLOAD_SHA256: &str =
    "28aa23f39892d4a0ae399ca9c99d5f456fcd7a3a734404df12090c2b9771f524";

fn repo_root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_evidence(rel: &str) -> Vec<u8> {
    std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

fn hex_bytes(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn sha256_lf(bytes: &[u8]) -> String {
    let lf: Vec<u8> = bytes.iter().copied().filter(|&b| b != b'\r').collect();
    hex_bytes(&common::sha256(&lf))
}

fn slot_i(v: i32) -> Slot {
    Slot {
        kind: slot_kind::INTEGER,
        value: v,
    }
}

fn slot_r(v: f32) -> Slot {
    Slot {
        kind: slot_kind::REAL,
        value: v.to_bits() as i32,
    }
}

fn slot_b(v: bool) -> Slot {
    Slot {
        kind: slot_kind::BOOLEAN,
        value: i32::from(v),
    }
}

fn slot_h(h: i32) -> Slot {
    Slot {
        kind: slot_kind::HANDLE,
        value: h,
    }
}

fn slot_s(id: i32) -> Slot {
    Slot {
        kind: slot_kind::STRING,
        value: id,
    }
}

fn real_of(slot: Slot) -> f32 {
    f32::from_bits(slot.value as u32)
}

fn spawn_unit(core: &mut TickExecCore, player_slot: i32, unit_id: i32, x: f32, y: f32) -> i32 {
    let p = PLAYER_HANDLE_BASE + player_slot;
    core.try_call(
        "CreateUnit",
        &[
            slot_h(p),
            slot_i(unit_id),
            slot_r(x),
            slot_r(y),
            slot_r(0.0),
        ],
    )
    .expect("CreateUnit")
    .value
}

#[test]
fn is_unit_in_region_reads_current_position_and_requires_both_handles() {
    let mut core = TickExecCore::new();
    let region = core.try_call("CreateRegion", &[]).unwrap().value;
    core.try_call(
        "RegionAddCell",
        &[slot_h(region), slot_r(33.0), slot_r(33.0)],
    )
    .unwrap();
    let unit = spawn_unit(&mut core, 0, 0x6866_6f6f, 34.0, 37.0);
    let contains = |core: &mut TickExecCore, region, unit| {
        core.try_call("IsUnitInRegion", &[slot_h(region), slot_h(unit)])
            .unwrap()
    };
    assert_eq!(contains(&mut core, region, unit), slot_b(true));
    assert_eq!(contains(&mut core, region, 0), slot_b(false));
    assert_eq!(contains(&mut core, 0, unit), slot_b(false));
    core.try_call("SetUnitX", &[slot_h(unit), slot_r(66.0)])
        .unwrap();
    assert_eq!(contains(&mut core, region, unit), slot_b(false));
}

#[test]
fn e0_evidence_hashes_and_140_authority_table() {
    let static_raw = read_evidence("evidence/summaries/e0318-unit-static.txt");
    let uemu_raw = read_evidence("evidence/summaries/e0318-unit-uemu.txt");
    let static_probe = read_evidence("evidence/parsers/probe_e0318_unit_static.py");
    let uemu_probe = read_evidence("evidence/parsers/probe_e0318_uemu.py");

    assert_eq!(sha256_lf(&static_raw), SHA_STATIC_SUMMARY);
    assert_eq!(sha256_lf(&uemu_raw), SHA_UEMU_SUMMARY);
    assert_eq!(sha256_lf(&static_probe), SHA_STATIC_PROBE);
    assert_eq!(sha256_lf(&uemu_probe), SHA_UEMU_PROBE);

    let static_txt = String::from_utf8(static_raw).expect("utf8");
    let uemu_txt = String::from_utf8(uemu_raw).expect("utf8");
    assert!(static_txt.contains("断言 99/99 PASS"));
    assert!(static_txt.contains(UNIT_ATTRS_NAMES_SHA1));
    assert!(static_txt.contains(UNIT_ATTRS_VA_SHA1));
    assert!(uemu_txt.contains("111/111"));
    assert!(uemu_txt.contains(UEMU_PAYLOAD_SHA256));

    // 140 名有序表 sha1 与 name=fn sha1 机械复算。
    assert_eq!(UNIT_ATTRS_NATIVES.len(), 140);
    let names_joined = UNIT_ATTRS_NATIVES
        .iter()
        .map(|s| s.name)
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(
        hex_bytes(&sha1(names_joined.as_bytes())),
        UNIT_ATTRS_NAMES_SHA1
    );

    let va_joined = UNIT_ATTRS_NATIVES
        .iter()
        .map(|s| format!("{}=0x{:x}", s.name, s.fn_va))
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(hex_bytes(&sha1(va_joined.as_bytes())), UNIT_ATTRS_VA_SHA1);

    // 桶划分 21 / 14 / 36 / 41 / 28，tag 体严格 11 个，fn_va 与 NATIVE_TABLE 140/140 对齐。
    let mut counts = [0usize; 5];
    let mut tag_names = BTreeSet::new();
    for spec in UNIT_ATTRS_NATIVES {
        match spec.bucket {
            UnitAttrBucket::Q2Movement => counts[0] += 1,
            UnitAttrBucket::Q3State => counts[1] += 1,
            UnitAttrBucket::Q4Appearance => counts[2] += 1,
            UnitAttrBucket::Q5Predicates => counts[3] += 1,
            UnitAttrBucket::Q6PoolEvents => counts[4] += 1,
        }
        if spec.tag_checked {
            tag_names.insert(spec.name);
        }
        let nt = NATIVE_TABLE
            .iter()
            .find(|e| e.name == spec.name)
            .unwrap_or_else(|| panic!("{} missing in NATIVE_TABLE", spec.name));
        assert_eq!(nt.fn_va, spec.fn_va, "fn_va mismatch for {}", spec.name);
    }
    assert_eq!(counts, [21, 14, 36, 41, 28]);
    assert_eq!(
        tag_names,
        BTreeSet::from([
            "GetUnitDefaultMoveSpeed",
            "GetUnitFacing",
            "GetUnitLevel",
            "GetUnitMoveSpeed",
            "IsUnitPaused",
            "PauseUnit",
            "SetUnitExploded",
            "SetUnitInvulnerable",
            "SetUnitPathing",
            "ShowUnit",
            "UnitAddIndicator",
        ])
    );
}

/// T01–T04：位置三通道分叉（SetUnitX / SetUnitY 直写 z=0.0f 无打断；SetUnitPosition / Loc 先打断后 10 参移动令）。
#[test]
fn t01_to_t04_position_three_channels() {
    let mut core = TickExecCore::new();
    let u = spawn_unit(&mut core, 0, 0x6866_6f6f, 1.0, 7.0);
    core.unit_attrs_mut().enable_trace();

    // T01: SetUnitX -> vt_b8_read -> pos_build -> vt_b8_mover -> pos_write (12.5, 7.0, 0.0)，无 interrupt/vt_180。
    core.try_call("SetUnitX", &[slot_h(u), slot_r(12.5)])
        .unwrap();
    let t01 = core.unit_attrs_mut().take_trace();
    let sites01: Vec<&str> = t01.iter().map(|s| s.site).collect();
    assert_eq!(
        sites01,
        vec!["vt_b8_read", "pos_build", "vt_b8_mover", "pos_write"]
    );
    assert_eq!(t01[3].target_va, unit_attrs_va::POS_DIRECT_WRITE);
    assert_eq!(
        t01[3].args,
        vec![12.5_f32.to_bits(), 7.0_f32.to_bits(), 0.0_f32.to_bits()]
    );
    assert_eq!(core.unit_position(u), Some([12.5, 7.0]));

    // T02: SetUnitY -> 直写 (5.0, 23.75, 0.0)。
    core.write_back_unit_position(u, [5.0, 1.0]);
    core.try_call("SetUnitY", &[slot_h(u), slot_r(23.75)])
        .unwrap();
    let t02 = core.unit_attrs_mut().take_trace();
    assert_eq!(
        t02.iter().map(|s| s.site).collect::<Vec<_>>(),
        vec!["vt_b8_read", "pos_build", "vt_b8_mover", "pos_write"]
    );
    assert_eq!(
        t02[3].args,
        vec![5.0_f32.to_bits(), 23.75_f32.to_bits(), 0.0_f32.to_bits()]
    );
    assert_eq!(core.unit_position(u), Some([5.0, 23.75]));

    // T03: SetUnitPosition -> interrupt(1) 在 vt_180(10 args) 之前，无 b8 / b630。
    core.try_call(
        "SetUnitPosition",
        &[slot_h(u), slot_r(100.0), slot_r(200.0)],
    )
    .unwrap();
    let t03 = core.unit_attrs_mut().take_trace();
    assert_eq!(
        t03.iter().map(|s| s.site).collect::<Vec<_>>(),
        vec!["interrupt", "vt_180"]
    );
    assert_eq!(t03[0].target_va, unit_attrs_va::MOVE_INTERRUPT);
    assert_eq!(t03[0].args, vec![1]);
    assert_eq!(t03[1].args.len(), 10);
    assert_eq!(t03[1].args[0], 100.0_f32.to_bits());
    assert_eq!(t03[1].args[1], 200.0_f32.to_bits());
    assert_eq!(
        t03[1].args[2..],
        movement::MOVE_ORDER_10_TAIL_ARGS.map(|v| v as u32)
    );
    assert_eq!(core.unit_position(u), Some([100.0, 200.0]));

    // T04: SetUnitPositionLoc -> gate_loc(1.5, 2.5) -> interrupt -> vt_180。
    let loc = core
        .try_call("Location", &[slot_r(1.5), slot_r(2.5)])
        .unwrap()
        .value;
    core.try_call("SetUnitPositionLoc", &[slot_h(u), slot_h(loc)])
        .unwrap();
    let t04 = core.unit_attrs_mut().take_trace();
    assert_eq!(
        t04.iter().map(|s| s.site).collect::<Vec<_>>(),
        vec!["gate_loc", "interrupt", "vt_180"]
    );
    assert_eq!(t04[2].args[0], 1.5_f32.to_bits());
    assert_eq!(t04[2].args[1], 2.5_f32.to_bits());
    assert_eq!(core.unit_position(u), Some([1.5, 2.5]));
}

/// T05–T14：翼高、顶点色 K-2、GetUnitState、型别掩码 11/12/13 拒、建造进度 -1→100、三组旗位、暂停、警觉、睡眠唤醒。
#[test]
fn t05_to_t14_state_flags_types_alarm_sleep() {
    let mut core = TickExecCore::new();
    let u = spawn_unit(&mut core, 0, 0x6866_6f6f, 0.0, 0.0);
    core.unit_attrs_mut().enable_trace();

    // T05 & T06: FlyHeight 正值透传、<=0 夹 0.01f (0x6fb5939c)、selector=1、getter [+0x208]、null->0.0。
    core.try_call("SetUnitFlyHeight", &[slot_h(u), slot_r(34.5), slot_r(12.0)])
        .unwrap();
    let t05a = core.unit_attrs_mut().take_trace();
    assert_eq!(
        t05a[0].args,
        vec![34.5_f32.to_bits(), 12.0_f32.to_bits(), 1, 0]
    );
    let fh = real_of(core.try_call("GetUnitFlyHeight", &[slot_h(u)]).unwrap());
    assert_eq!(fh, 34.5);
    assert_eq!(
        real_of(core.try_call("GetUnitFlyHeight", &[slot_h(0)]).unwrap()),
        0.0
    );
    core.try_call("SetUnitFlyHeight", &[slot_h(u), slot_r(-5.0), slot_r(3.0)])
        .unwrap();
    let t05b = core.unit_attrs_mut().take_trace();
    assert_eq!(
        t05b[0].args,
        vec![
            FLY_HEIGHT_CLAMP_MIN.to_bits(),
            3.0_f32.to_bits(),
            1,
            unit_attrs_va::CONST_FLY_MIN
        ]
    );
    assert_eq!(
        real_of(core.try_call("GetUnitFlyHeight", &[slot_h(u)]).unwrap()),
        FLY_HEIGHT_CLAMP_MIN
    );

    // T07 & K-2: SetUnitVertexColor 两向量＋vt+0xb4 通知。
    core.try_call(
        "SetUnitVertexColor",
        &[slot_h(u), slot_i(10), slot_i(20), slot_i(30), slot_i(40)],
    )
    .unwrap();
    assert_eq!(
        core.unit_attrs().record(u).unwrap().vertex_color_2d4,
        0x280a_141e
    );
    core.try_call(
        "SetUnitVertexColor",
        &[slot_h(u), slot_i(-1), slot_i(300), slot_i(256), slot_i(0)],
    )
    .unwrap();
    assert_eq!(
        core.unit_attrs().record(u).unwrap().vertex_color_2d4,
        0x0000_ffff
    );
    let t07 = core.unit_attrs_mut().take_trace();
    assert_eq!(t07.iter().filter(|s| s.site == "vt_b4").count(), 2);

    // T08: GetUnitState 2/3 -> 42.0，4 / -1 / null -> 0.0 且转换器仅被调用 2 次。
    core.try_call("SetUnitState", &[slot_h(u), slot_i(2), slot_r(42.0)])
        .unwrap();
    core.try_call("SetUnitState", &[slot_h(u), slot_i(3), slot_r(42.0)])
        .unwrap();
    assert_eq!(
        real_of(
            core.try_call("GetUnitState", &[slot_h(u), slot_i(2)])
                .unwrap()
        ),
        42.0
    );
    assert_eq!(
        real_of(
            core.try_call("GetUnitState", &[slot_h(u), slot_i(3)])
                .unwrap()
        ),
        42.0
    );
    assert_eq!(
        real_of(
            core.try_call("GetUnitState", &[slot_h(u), slot_i(4)])
                .unwrap()
        ),
        0.0
    );
    assert_eq!(
        real_of(
            core.try_call("GetUnitState", &[slot_h(u), slot_i(-1)])
                .unwrap()
        ),
        0.0
    );
    assert_eq!(
        real_of(
            core.try_call("GetUnitState", &[slot_h(0), slot_i(2)])
                .unwrap()
        ),
        0.0
    );
    let t08 = core.unit_attrs_mut().take_trace();
    assert_eq!(t08.len(), 2);
    assert_eq!(t08[0].args[0], 2);
    assert_eq!(t08[1].args[0], 3);

    // T09: UnitAddType / UnitRemoveType 9 型掩码＋11/12/13 拒＋越界 21 拒＋null 0。
    assert_eq!(
        core.try_call("UnitAddType", &[slot_h(u), slot_i(15)])
            .unwrap()
            .value,
        1
    );
    assert_eq!(core.units()[&u].class_bits_248, 0x0008);
    assert_eq!(
        core.try_call("UnitAddType", &[slot_h(u), slot_i(20)])
            .unwrap()
            .value,
        1
    );
    assert_eq!(core.units()[&u].class_bits_248, 0x0808);
    for rej in [8, 11, 12, 13, 21] {
        assert_eq!(
            core.try_call("UnitAddType", &[slot_h(u), slot_i(rej)])
                .unwrap()
                .value,
            0
        );
    }
    assert_eq!(
        core.try_call("UnitRemoveType", &[slot_h(u), slot_i(15)])
            .unwrap()
            .value,
        1
    );
    assert_eq!(core.units()[&u].class_bits_248, 0x0800);
    assert_eq!(
        core.try_call("UnitAddType", &[slot_h(0), slot_i(15)])
            .unwrap()
            .value,
        0
    );

    // T10: UnitSetConstructionProgress 无符号 min(p as u32, 100)：-1→100、150→100、50→50、0→0、null 无调用。
    for (inp, exp) in [(-1, 100u32), (150, 100), (50, 50), (0, 0)] {
        core.try_call("UnitSetConstructionProgress", &[slot_h(u), slot_i(inp)])
            .unwrap();
        assert_eq!(
            core.unit_attrs().record(u).unwrap().construction_progress,
            exp
        );
    }
    let _ = core.unit_attrs_mut().take_trace();
    core.try_call("UnitSetConstructionProgress", &[slot_h(0), slot_i(50)])
        .unwrap();
    assert!(core.unit_attrs_mut().take_trace().is_empty());

    // T11: AltIcon(0x200) / Exploded(0x2000) / CreepGuard(bit2)。
    core.try_call("UnitSetUsesAltIcon", &[slot_h(u), slot_b(true)])
        .unwrap();
    assert_ne!(
        core.unit_attrs().record(u).unwrap().flags_280 & unit_field_bits::FLAGS_280_ALT_ICON,
        0
    );
    core.try_call("UnitSetUsesAltIcon", &[slot_h(u), slot_b(false)])
        .unwrap();
    assert_eq!(
        core.unit_attrs().record(u).unwrap().flags_280 & unit_field_bits::FLAGS_280_ALT_ICON,
        0
    );

    core.try_call("SetUnitExploded", &[slot_h(u), slot_b(true)])
        .unwrap();
    assert_ne!(core.units()[&u].flags_5c & unit_flags_5c::EXPLODED, 0);
    core.try_call("SetUnitExploded", &[slot_h(u), slot_b(false)])
        .unwrap();
    assert_eq!(core.units()[&u].flags_5c & unit_flags_5c::EXPLODED, 0);

    core.try_call("SetUnitCreepGuard", &[slot_h(u), slot_b(true)])
        .unwrap();
    assert_ne!(
        core.unit_attrs().record(u).unwrap().flags_60 & unit_field_bits::FLAGS_60_CREEP_GUARD,
        0
    );
    core.try_call("SetUnitCreepGuard", &[slot_h(u), slot_b(false)])
        .unwrap();
    assert_eq!(
        core.unit_attrs().record(u).unwrap().flags_60 & unit_field_bits::FLAGS_60_CREEP_GUARD,
        0
    );

    // T12: PauseUnit / IsUnitPaused bit21。
    assert_eq!(
        core.try_call("IsUnitPaused", &[slot_h(u)]).unwrap().value,
        0
    );
    core.try_call("PauseUnit", &[slot_h(u), slot_b(true)])
        .unwrap();
    assert_eq!(
        core.try_call("IsUnitPaused", &[slot_h(u)]).unwrap().value,
        1
    );
    assert_ne!(core.units()[&u].flags_5c & unit_flags_5c::PAUSED, 0);
    core.try_call("PauseUnit", &[slot_h(u), slot_b(false)])
        .unwrap();
    assert_eq!(
        core.try_call("IsUnitPaused", &[slot_h(u)]).unwrap().value,
        0
    );

    // T13: UnitIgnoreAlarm / Toggled：查询 (0,0,1,1)＋bit7。
    let _ = core.unit_attrs_mut().take_trace();
    assert_eq!(
        core.try_call("UnitIgnoreAlarm", &[slot_h(u), slot_b(true)])
            .unwrap()
            .value,
        1
    );
    assert_eq!(
        core.try_call("UnitIgnoreAlarmToggled", &[slot_h(u)])
            .unwrap()
            .value,
        1
    );
    assert_eq!(
        core.try_call("UnitIgnoreAlarm", &[slot_h(u), slot_b(false)])
            .unwrap()
            .value,
        1
    );
    assert_eq!(
        core.try_call("UnitIgnoreAlarmToggled", &[slot_h(u)])
            .unwrap()
            .value,
        0
    );
    let t13 = core.unit_attrs_mut().take_trace();
    assert_eq!(t13[0].args, vec![0, 0, 1, 1]);

    // T14: UnitIsSleeping / UnitWakeUp：查询 (1,0,1,1)＋vt+0x300(1,0)。
    core.unit_attrs_mut()
        .record_or_default_mut(u)
        .attr_sleep_flags_20 = unit_field_bits::ATTR_20_BIT7;
    assert_eq!(
        core.try_call("UnitIsSleeping", &[slot_h(u)]).unwrap().value,
        1
    );
    core.try_call("UnitWakeUp", &[slot_h(u)]).unwrap();
    assert_eq!(
        core.try_call("UnitIsSleeping", &[slot_h(u)]).unwrap().value,
        0
    );
    let t14 = core.unit_attrs_mut().take_trace();
    assert_eq!(t14[0].args, vec![1, 0, 1, 1]);
    let wake = t14.iter().find(|s| s.site == "vt_300").expect("vt+0x300");
    assert_eq!(wake.args, vec![1, 0]);
}

/// T15–T27：Kill/Invuln、Indicator、Facing RAD2DEG/DEG2RAD、Food、Inventory6/ResetCooldown、PropWindow、
/// AddSleep 三分支、RemoveBuffsEx 九参栈序、GroupAdd/Remove、TimedLife 邻接、SetUnitColor/Scale、AcquireRange。
#[test]
fn t15_to_t27_remaining_true_byte_vectors() {
    let mut core = TickExecCore::new();
    let uid = 0x6866_6f6f;
    let u = spawn_unit(&mut core, 3, uid, 10.0, 20.0);
    core.unit_attrs_mut().register_type_data(
        uid,
        UnitTypeDataFace {
            point_value: 150,
            food_made: 2,
            food_used: 3,
            base_level: 4,
            race_id: 1,
            default_move_speed: 300.0,
            default_acquire_range: 500.0,
            ..UnitTypeDataFace::default()
        },
    );
    core.terrain_widget_mut().widgets.insert(
        u,
        WidgetRecord::new(
            WidgetKind::Unit,
            100.0,
            0.0,
            100.0,
            0.0,
            (10.0, 20.0),
            (0.0, 0.0),
        ),
    );
    core.unit_attrs_mut().enable_trace();

    // T15: KillUnit -> vt+0x124(0.0f)（无 tag 门），SetUnitInvulnerable -> tag 门 + vt+0xa8。
    // ATTRPUB-W（E-0264 增补⑥，battle R109）起 kill_unit 追加死亡退订衔接四跳——原版退订站
    // ＝死亡处理器 FUN_6f656da0 调 FUN_6f67fc20/FUN_6f67fd40 → FUN_6f3c64f0（只退订＋句柄
    // 字段清零，不清属性值；E-0264 面⑤ callee 级＋⑥ 门序），产品衔接于死亡入口；
    // 首跳 vt_124 契约与实参不变。
    core.try_call("KillUnit", &[slot_h(u)]).unwrap();
    let t15k = core.unit_attrs_mut().take_trace();
    assert_eq!(
        t15k.iter().map(|s| s.site).collect::<Vec<_>>(),
        vec![
            "vt_124",
            "attr_publish_station",
            "attr_unsubscribe",
            "attr_publish_station",
            "attr_unsubscribe",
        ]
    );
    assert_eq!(t15k[0].args, vec![0.0_f32.to_bits()]);
    assert_eq!(core.terrain_widget().widgets[&u].get_life(), 0.0);
    core.try_call("KillUnit", &[slot_h(0)]).unwrap();
    assert!(core.unit_attrs_mut().take_trace().is_empty());

    core.try_call("SetUnitInvulnerable", &[slot_h(u), slot_b(false)])
        .unwrap();
    let t15i = core.unit_attrs_mut().take_trace();
    assert_eq!(
        t15i.iter().map(|s| s.site).collect::<Vec<_>>(),
        vec!["gate_tag", "vt_a8"]
    );
    assert_eq!(t15i[1].args, vec![0]);

    // T16: UnitAddIndicator -> tag + 0x6f34f3a0(1,0) + 0x6f364120(unit, 0, &argb=0x280a141e)。
    core.try_call(
        "UnitAddIndicator",
        &[slot_h(u), slot_i(10), slot_i(20), slot_i(30), slot_i(40)],
    )
    .unwrap();
    let t16 = core.unit_attrs_mut().take_trace();
    assert_eq!(
        t16.iter().map(|s| s.site).collect::<Vec<_>>(),
        vec!["gate_tag", "indicator_ctx", "indicator_add"]
    );
    assert_eq!(t16[1].this_handle, 1);
    assert_eq!(t16[1].args, vec![0]);
    assert_eq!(t16[2].args, vec![u as u32, 0, 0x280a_141e]);

    // T17: GetUnitFacing(RAD2DEG 57.29578) / SetUnitFacing(DEG2RAD 0.0174533 -> 0x6f03d5c0)。
    core.unit_attrs_mut().record_or_default_mut(u).facing_rad = 1.0;
    let deg = real_of(core.try_call("GetUnitFacing", &[slot_h(u)]).unwrap());
    assert!((deg - RAD2DEG).abs() < 1e-4);
    let t17g = core.unit_attrs_mut().take_trace();
    assert_eq!(t17g[3].target_va, unit_attrs_va::SOFT_MUL);
    assert_eq!(t17g[3].args[2], unit_attrs_va::CONST_RAD2DEG);

    core.try_call("SetUnitFacing", &[slot_h(u), slot_r(90.0)])
        .unwrap();
    let t17s = core.unit_attrs_mut().take_trace();
    assert_eq!(t17s[0].target_va, unit_attrs_va::SOFT_MUL);
    assert_eq!(t17s[0].args[2], unit_attrs_va::CONST_DEG2RAD);
    assert_eq!(t17s[2].target_va, unit_attrs_va::FACING_APPLY);
    assert_eq!(t17s[2].args[1], 0);
    let expected_rad = war3::world_runtime::softfloat::soft_mul(90.0, DEG2RAD);
    assert_eq!(
        core.unit_attrs().record(u).unwrap().facing_rad.to_bits(),
        expected_rad.to_bits()
    );

    // T18: GetUnitFoodMade -> 2、GetUnitFoodUsed -> 3，空句柄返 0 且不调用尾跳。
    assert_eq!(
        core.try_call("GetUnitFoodMade", &[slot_h(u)])
            .unwrap()
            .value,
        2
    );
    assert_eq!(
        core.try_call("GetUnitFoodUsed", &[slot_h(u)])
            .unwrap()
            .value,
        3
    );
    assert_eq!(core.unit_attrs_mut().take_trace().len(), 2);
    assert_eq!(
        core.try_call("GetUnitFoodMade", &[slot_h(0)])
            .unwrap()
            .value,
        0
    );
    assert_eq!(
        core.try_call("GetUnitFoodUsed", &[slot_h(0)])
            .unwrap()
            .value,
        0
    );
    assert!(core.unit_attrs_mut().take_trace().is_empty());

    // T19: UnitInventorySize（接 E-0309 6 格背包 -> 6；无背包 -> 0）+ UnitResetCooldown 保持 E-0310 消费面。
    assert_eq!(
        core.try_call("UnitInventorySize", &[slot_h(u)])
            .unwrap()
            .value,
        0
    );
    assert!(core.unit_attach_inventory(u, AbilityInventory::new(6, 6.0)));
    let _ = core.unit_attrs_mut().take_trace();
    assert_eq!(
        core.try_call("UnitInventorySize", &[slot_h(u)])
            .unwrap()
            .value,
        6
    );
    assert_eq!(
        core.try_call("UnitInventorySize", &[slot_h(0)])
            .unwrap()
            .value,
        0
    );
    let t19 = core.unit_attrs_mut().take_trace();
    assert_eq!(
        t19.iter().map(|s| s.site).collect::<Vec<_>>(),
        vec!["inventory_pred", "inventory_size_tail"]
    );
    // UnitResetCooldown 经 spell_natives.rs 正常执行且 T19 尾跳契约核可独立对拍。
    core.try_call("UnitResetCooldown", &[slot_h(u)]).unwrap();
    state::unit_reset_cooldown_trace(core.unit_attrs_mut(), u);
    let t19c = core.unit_attrs_mut().take_trace();
    assert_eq!(t19c[0].target_va, unit_attrs_va::RESET_COOLDOWN_TAIL);

    // T20: SetUnitPropWindow -> vt+0xc4(10.0f.to_bits())。
    core.try_call("SetUnitPropWindow", &[slot_h(u), slot_r(10.0)])
        .unwrap();
    let t20 = core.unit_attrs_mut().take_trace();
    assert_eq!(t20[0].site, "vt_c4");
    assert_eq!(t20[0].args, vec![10.0_f32.to_bits()]);
    assert_eq!(
        real_of(core.try_call("GetUnitPropWindow", &[slot_h(u)]).unwrap()),
        10.0
    );

    // T21: UnitAddSleep 三分支（Can (0,0,1,1)；attr+flag1 无核；attr+flag0 调 0x6f471160；无attr+flag1 尾跳 0x6f4e3a00）。
    core.try_call("UnitAddSleep", &[slot_h(u), slot_b(true)])
        .unwrap();
    let t21a = core.unit_attrs_mut().take_trace();
    assert_eq!(t21a.len(), 1);
    assert_eq!(t21a[0].args, vec![0, 0, 1, 1]);

    core.try_call("UnitAddSleep", &[slot_h(u), slot_b(false)])
        .unwrap();
    let t21b = core.unit_attrs_mut().take_trace();
    assert_eq!(t21b.len(), 2);
    assert_eq!(t21b[1].target_va, unit_attrs_va::SLEEP_ATTR_APPLY);

    core.try_call("UnitAddSleep", &[slot_h(u), slot_b(true)])
        .unwrap();
    let t21c = core.unit_attrs_mut().take_trace();
    assert_eq!(t21c.len(), 2);
    assert_eq!(t21c[1].target_va, unit_attrs_va::SLEEP_ADD_TAIL);

    // T22: UnitRemoveBuffsEx 九栈实参序 [14, 13, 15, 16, 17, 11, 12, 0, 1]（d,c,e,f,g,a,b,0,1）。
    core.try_call(
        "UnitRemoveBuffsEx",
        &[
            slot_h(u),
            slot_i(11),
            slot_i(12),
            slot_i(13),
            slot_i(14),
            slot_i(15),
            slot_i(16),
            slot_i(17),
        ],
    )
    .unwrap();
    let t22 = core.unit_attrs_mut().take_trace();
    assert_eq!(t22[0].target_va, unit_attrs_va::BUFF_REMOVE_CORE);
    assert_eq!(t22[0].args, vec![14, 13, 15, 16, 17, 11, 12, 0, 1]);

    // T23: GroupAddUnit / GroupRemoveUnit（组门＋单位门→0x6f209ef0/0x6f2270f0；null 不调用）。
    let g = core.try_call("CreateGroup", &[]).unwrap().value;
    core.try_call("GroupAddUnit", &[slot_h(g), slot_h(u)])
        .unwrap();
    assert_eq!(
        core.try_call("IsUnitInGroup", &[slot_h(u), slot_h(g)])
            .unwrap()
            .value,
        1
    );
    core.try_call("GroupRemoveUnit", &[slot_h(g), slot_h(u)])
        .unwrap();
    assert_eq!(
        core.try_call("IsUnitInGroup", &[slot_h(u), slot_h(g)])
            .unwrap()
            .value,
        0
    );
    let t23 = core.unit_attrs_mut().take_trace();
    assert!(t23
        .iter()
        .any(|s| s.target_va == unit_attrs_va::GROUP_ADD_UNIT));
    assert!(t23
        .iter()
        .any(|s| s.target_va == unit_attrs_va::GROUP_REMOVE_UNIT));
    core.try_call("GroupAddUnit", &[slot_h(g), slot_h(0)])
        .unwrap();
    assert!(core.unit_attrs_mut().take_trace().is_empty());

    // T24: 邻接计时生命契约（140 外 K-1）：0x200 置位时结清 -food 并清 0x300；无 0x200 位短路。
    core.unit_attrs_mut().record_or_default_mut(u).flags_64 = unit_field_bits::FLAGS_64_FOOD_MASK;
    let delta =
        state::apply_timed_life_adjacent(core.unit_attrs_mut(), u, 3, uid, 0x4254_4c46, 10.0);
    assert_eq!(delta, Some(-3));
    assert_eq!(
        core.unit_attrs().record(u).unwrap().flags_64 & unit_field_bits::FLAGS_64_FOOD_MASK,
        0
    );
    let delta2 =
        state::apply_timed_life_adjacent(core.unit_attrs_mut(), u, 3, uid, 0x4254_4c46, 10.0);
    assert_eq!(delta2, None);
    let _ = core.unit_attrs_mut().take_trace();

    // T25 & T26: SetUnitColor（vt+0x64 -> 0x6f6a1200 -> 0x6f3599b0(1)）& SetUnitScale（model -> 0x6f18ed50(2, scale)）。
    core.try_call("SetUnitColor", &[slot_h(u), slot_h(5)])
        .unwrap();
    let t25 = core.unit_attrs_mut().take_trace();
    assert_eq!(
        t25.iter().map(|s| s.site).collect::<Vec<_>>(),
        vec!["vt_64", "color_set", "color_notify_tail"]
    );
    assert_eq!(t25[2].args, vec![1]);

    core.try_call(
        "SetUnitScale",
        &[slot_h(u), slot_r(2.0), slot_r(2.0), slot_r(2.0)],
    )
    .unwrap();
    let t26 = core.unit_attrs_mut().take_trace();
    assert_eq!(t26[1].target_va, unit_attrs_va::SCALE_SET);
    assert_eq!(t26[1].args, vec![2, 2.0_f32.to_bits()]);

    // T27: GetUnitAcquireRange -> 0x6f666a20 -> 500.0。
    let acq = real_of(core.try_call("GetUnitAcquireRange", &[slot_h(u)]).unwrap());
    assert_eq!(acq, 500.0);
    let t27 = core.unit_attrs_mut().take_trace();
    assert_eq!(t27[0].target_va, unit_attrs_va::ACQUIRE_RANGE_GET);
}

/// U5–U8 综合端到端：伤害入口分流、K-3 点值、K-4 归属同盟、商店与池、19 名事件泵与 RestoreUnit 复用 G2-W。
#[test]
fn u5_to_u8_damage_stock_pool_ally_events_and_restore_unit() {
    let mut core = TickExecCore::new();
    core.set_literal_strings(&[
        "footman".to_string(),
        "missionA".to_string(),
        "hero1".to_string(),
        "cache.w3v".to_string(),
        "attack".to_string(),
    ]);
    core.typed_unit_name_register("footman", 0x6866_6f6f);
    let p0 = PLAYER_HANDLE_BASE;
    let p1 = PLAYER_HANDLE_BASE + 1;

    // U8 CreateUnitByName / UnitId / UnitId2String / K-3 GetUnitPointValueByType
    assert_eq!(
        core.try_call("UnitId", &[slot_s(0)]).unwrap().value,
        0x6866_6f6f
    );
    assert_eq!(
        core.try_call("UnitId2String", &[slot_i(0x6866_6f6f)])
            .unwrap()
            .value,
        0
    );
    let u = core
        .try_call(
            "CreateUnitByName",
            &[
                slot_h(p0),
                slot_s(0),
                slot_r(10.0),
                slot_r(20.0),
                slot_r(90.0),
            ],
        )
        .unwrap()
        .value;
    assert_ne!(u, 0);
    core.unit_attrs_mut().register_type_data(
        0x6866_6f6f,
        UnitTypeDataFace {
            point_value: 250,
            food_used: 2,
            ..UnitTypeDataFace::default()
        },
    );
    assert_eq!(
        core.try_call("GetUnitPointValue", &[slot_h(u)])
            .unwrap()
            .value,
        250
    );
    assert_eq!(
        core.try_call("GetUnitPointValueByType", &[slot_i(0x6866_6f6f)])
            .unwrap()
            .value,
        250
    );

    // U5 UnitDamagePoint 参数界与延迟分流 + UnitDamageTarget widget 门
    let u2 = spawn_unit(&mut core, 1, 0x6866_6f6f, 12.0, 20.0);
    assert_eq!(
        core.try_call(
            "UnitDamagePoint",
            &[
                slot_h(u),
                slot_r(0.0),
                slot_r(100.0),
                slot_r(10.0),
                slot_r(20.0),
                slot_r(25.0),
                slot_b(true),
                slot_b(false),
                slot_h(1),
                slot_h(4),
                slot_h(0),
            ],
        )
        .unwrap()
        .value,
        1
    );
    assert_eq!(
        core.try_call(
            "UnitDamagePoint",
            &[
                slot_h(u),
                slot_r(0.5),
                slot_r(100.0),
                slot_r(10.0),
                slot_r(20.0),
                slot_r(25.0),
                slot_b(true),
                slot_b(true),
                slot_h(1),
                slot_h(4),
                slot_h(0),
            ],
        )
        .unwrap()
        .value,
        1
    );
    // 越界 attack_type=8 拒
    assert_eq!(
        core.try_call(
            "UnitDamagePoint",
            &[
                slot_h(u),
                slot_r(0.0),
                slot_r(100.0),
                slot_r(10.0),
                slot_r(20.0),
                slot_r(25.0),
                slot_b(true),
                slot_b(false),
                slot_h(8),
                slot_h(4),
                slot_h(0),
            ],
        )
        .unwrap()
        .value,
        0
    );
    assert_eq!(
        core.try_call(
            "UnitDamageTarget",
            &[
                slot_h(u),
                slot_h(u2),
                slot_r(15.0),
                slot_b(true),
                slot_b(false),
                slot_h(1),
                slot_h(4),
                slot_h(0)
            ],
        )
        .unwrap()
        .value,
        1
    );
    assert_eq!(
        core.try_call(
            "UnitDamageTarget",
            &[
                slot_h(u),
                slot_h(0),
                slot_r(15.0),
                slot_b(true),
                slot_b(false),
                slot_h(1),
                slot_h(4),
                slot_h(0)
            ],
        )
        .unwrap()
        .value,
        0
    );

    // U4 SetUnitUseFood 幂等传导到玩家 RESOURCE_FOOD_USED
    core.try_call("SetUnitUseFood", &[slot_h(u), slot_b(true)])
        .unwrap();
    core.try_call("SetUnitUseFood", &[slot_h(u), slot_b(true)])
        .unwrap();
    assert_eq!(core.player_state(0, 5), Some(2));
    core.try_call("SetUnitUseFood", &[slot_h(u), slot_b(false)])
        .unwrap();
    assert_eq!(core.player_state(0, 5), Some(0));

    // U6 动画稀有度 + 商店 + 单位池。
    // 极性按 E-0332 更正（事实⑨／S3 pins 6／D 节 WithRarity 四例：rarity 1→旗 0x20 留最小权重、其余→0x10
    // 留最大权重；0→0x10、2→0x10、5→0x10）——推翻 E-0318 ④ 旧读法「1→0x10、其余→0x20」。
    core.try_call(
        "SetUnitAnimationWithRarity",
        &[slot_h(u), slot_s(4), slot_h(1)],
    )
    .unwrap();
    assert_eq!(
        core.unit_attrs().record(u).unwrap().animation_rarity_flag,
        Some(0x20)
    );
    core.try_call(
        "SetUnitAnimationWithRarity",
        &[slot_h(u), slot_s(4), slot_h(0)],
    )
    .unwrap();
    assert_eq!(
        core.unit_attrs().record(u).unwrap().animation_rarity_flag,
        Some(0x10)
    );
    let pool = core.try_call("CreateUnitPool", &[]).unwrap().value;
    core.try_call(
        "UnitPoolAddUnitType",
        &[slot_h(pool), slot_i(0x6866_6f6f), slot_r(1.0)],
    )
    .unwrap();
    // V6：PlaceRandomUnit 池布局（单项权重 1.0，阈值 ∈ [0,1) 恒中首项）→ 实际造单位返回句柄。
    core.unit_attrs_mut().enable_trace();
    let placed = core
        .try_call(
            "PlaceRandomUnit",
            &[
                slot_h(pool),
                slot_h(p0),
                slot_r(0.0),
                slot_r(0.0),
                slot_r(0.0),
            ],
        )
        .unwrap()
        .value;
    assert_ne!(placed, 0, "池非空→选中并造单位");
    let pool_threshold = core.unit_attrs_mut().take_trace();
    assert!(pool_threshold
        .iter()
        .any(|s| s.target_va == unit_attrs_va::POOL_THRESHOLD));
    core.try_call(
        "UnitPoolRemoveUnitType",
        &[slot_h(pool), slot_i(0x6866_6f6f)],
    )
    .unwrap();
    core.try_call("DestroyUnitPool", &[slot_h(pool)]).unwrap();
    assert!(core.unit_attrs().unit_pool(pool).is_none());

    // U7 K-4 归属与同盟（V2：掩码恒取 whichPlayer 域根 type0 槽、无相等短路）
    assert_eq!(
        core.try_call("IsUnitOwnedByPlayer", &[slot_h(u), slot_h(p0)])
            .unwrap()
            .value,
        1
    );
    assert_eq!(
        core.try_call("IsUnitOwnedByPlayer", &[slot_h(u), slot_h(p1)])
            .unwrap()
            .value,
        0
    );
    // 无相等短路：属主同槽但联盟表空 → 仍 0。
    assert_eq!(
        core.try_call("IsUnitAlly", &[slot_h(u), slot_h(p0)])
            .unwrap()
            .value,
        0
    );
    assert_eq!(
        core.try_call("IsUnitAlly", &[slot_h(u), slot_h(p1)])
            .unwrap()
            .value,
        0
    );
    assert_eq!(
        core.try_call("IsUnitEnemy", &[slot_h(u), slot_h(p1)])
            .unwrap()
            .value,
        1
    );
    // V2：写 whichPlayer(p1) 域 type0 掩码含属主位 p0 → IsUnitAlly(u, p1)=1。
    core.try_call(
        "SetPlayerAlliance",
        &[slot_h(p1), slot_h(p0), slot_h(0), slot_b(true)],
    )
    .unwrap();
    assert_eq!(
        core.try_call("IsUnitAlly", &[slot_h(u), slot_h(p1)])
            .unwrap()
            .value,
        1
    );
    assert_eq!(
        core.try_call("IsUnitEnemy", &[slot_h(u), slot_h(p1)])
            .unwrap()
            .value,
        0
    );

    // U8 19 名事件取值经统一事件泵
    for &getter in &pool_events::EVENT_PUMP_GETTERS {
        assert_eq!(core.try_call(getter, &[]).unwrap().value, 0);
    }
    core.unit_attrs_mut().set_event_slot("GetBuyingUnit", u);
    assert_eq!(core.try_call("GetBuyingUnit", &[]).unwrap().value, u);
    assert!(core.try_call("GetEnteringUnit", &[]).is_err());
    core.unit_attrs_mut().clear_event_pump();

    // U8 RestoreUnit 复用 G2-W GameCacheStore
    let gc = core.try_call("InitGameCache", &[slot_s(3)]).unwrap().value;
    assert_eq!(
        core.try_call("StoreUnit", &[slot_h(gc), slot_s(1), slot_s(2), slot_h(u)])
            .unwrap()
            .value,
        1
    );
    // V5 / ⑨：存编单位型名可达→重建造单位并返句柄（正路径）。
    let restored = core
        .try_call(
            "RestoreUnit",
            &[
                slot_h(gc),
                slot_s(1),
                slot_s(2),
                slot_h(p0),
                slot_r(50.0),
                slot_r(60.0),
                slot_r(90.0),
            ],
        )
        .unwrap()
        .value;
    assert_ne!(restored, 0, "型名可达→重建返回句柄");
    assert!(core.unit_attrs().events.iter().any(|e| matches!(
        e,
        UnitBoundaryEvent::RestoreUnitRequest { stored_unit, x, y, z, .. }
            if *stored_unit == u && *x == 50.0 && *y == 60.0 && *z == 0.0
    )));
    let rebuild_trace = core.unit_attrs_mut().take_trace();
    assert!(rebuild_trace
        .iter()
        .any(|s| s.target_va == unit_attrs_va::UNIT_NAME_RESOLVE));
    assert!(rebuild_trace
        .iter()
        .any(|s| s.target_va == unit_attrs_va::RESTORE_REBUILD && s.args.len() == 5));
    // 无缓存条目直接返 0
    assert_eq!(
        core.try_call(
            "RestoreUnit",
            &[
                slot_h(gc),
                slot_s(1),
                slot_s(0),
                slot_h(p0),
                slot_r(0.0),
                slot_r(0.0),
                slot_r(0.0)
            ],
        )
        .unwrap()
        .value,
        0
    );
}

/// E-0318 增补一（V1–V6）真字节向量锁：英雄等级域、联盟/迷雾/侦测/型别分派、
/// ctx 槽 7 与 *Counted 序、伤害包回填与延迟分流、ShowUnit 两趟序与集结对象链、
/// 池加权首过阈与迷雾核拼字三态。
#[test]
fn v1_to_v6_precision_contracts() {
    use war3::world_runtime::camera_fog::fog_map::FogOfWarGrid;
    use war3::world_runtime::unit_attrs::CTX_FILTER_SLOT;

    // ── V1 等级域：英雄类走英雄体、幻象回落、main_class_byte 覆写 ──
    let mut state = UnitAttrState::default();
    state.register_type_data(
        0x6866_6f6f,
        UnitTypeDataFace {
            base_level: 3,
            ..UnitTypeDataFace::default()
        },
    );
    state.register_type_data(
        0x4866_6f6f,
        UnitTypeDataFace {
            base_level: 4,
            ..UnitTypeDataFace::default()
        },
    );
    // 小写类（'h'）非英雄体 → base_level。
    assert_eq!(
        appearance::get_unit_level(&mut state, 900, 0x6866_6f6f, None, 0, Some(7)),
        3
    );
    // 大写类（'H'）+ 非幻象 → 英雄等级（AGILE+1 产品面＝hero_level）。
    assert_eq!(
        appearance::get_unit_level(&mut state, 901, 0x4866_6f6f, None, 0, Some(7)),
        7
    );
    // 幻象位 → 英雄体回落 base_level。
    assert_eq!(
        appearance::get_unit_level(
            &mut state,
            902,
            0x4866_6f6f,
            None,
            unit_flags_5c::ILLUSION,
            Some(7)
        ),
        4
    );
    // main_class_byte 覆写：小写 id + 'Z' 类 → 英雄体。
    assert_eq!(
        appearance::get_unit_level(&mut state, 903, 0x6866_6f6f, Some(b'Z'), 0, Some(9)),
        9
    );

    // ── V2 联盟/侦测纯判据（无相等短路、低 5 位回卷） ──
    assert!(predicates::is_unit_ally(0, 0, 1), "属主位在掩码内");
    assert!(
        !predicates::is_unit_ally(0, 0, 0),
        "空掩码=false（无相等短路）"
    );
    assert!(predicates::is_unit_ally(32, 0, 1), "属主 32 低 5 位=0");
    assert!(predicates::is_unit_ally(5, 0, 1 << 5), "属主 5 测位 5");
    assert!(
        !predicates::is_unit_ally(0, 32, u32::MAX),
        "whichPlayer≥32 拒"
    );
    assert!(predicates::is_unit_detected(1 << 3, 3));
    assert!(!predicates::is_unit_detected(1 << 3, 4));
    assert!(
        predicates::is_unit_detected(1 << 3, 35),
        "玩家字节低 5 位回卷"
    );

    // ── V2 桥面：型别分派 / 侦测位图 / 迷雾拼字三态 ──
    let mut core = TickExecCore::new();
    let u = spawn_unit(&mut core, 0, 0x6866_6f6f, 0.0, 0.0);
    let p0 = PLAYER_HANDLE_BASE;
    core.unit_attrs_mut().register_type_data(
        0x6866_6f6f,
        UnitTypeDataFace {
            class_bits_248: 0x0001,
            ..UnitTypeDataFace::default()
        },
    );
    // IsUnitIdType：9→掩码命中；10→不同位；11→拒；21→恒拒；类别 0 → 首字节大写判。
    assert_eq!(
        core.try_call("IsUnitIdType", &[slot_i(0x6866_6f6f), slot_i(9)])
            .unwrap()
            .value,
        1
    );
    assert_eq!(
        core.try_call("IsUnitIdType", &[slot_i(0x6866_6f6f), slot_i(10)])
            .unwrap()
            .value,
        0
    );
    assert_eq!(
        core.try_call("IsUnitIdType", &[slot_i(0x6866_6f6f), slot_i(11)])
            .unwrap()
            .value,
        0
    );
    assert_eq!(
        core.try_call("IsUnitIdType", &[slot_i(0x6866_6f6f), slot_i(21)])
            .unwrap()
            .value,
        0
    );
    assert_eq!(
        core.try_call("IsUnitIdType", &[slot_i(0x4168_666f), slot_i(0)])
            .unwrap()
            .value,
        1
    );
    assert_eq!(
        core.try_call("IsUnitIdType", &[slot_i(0x6866_6f6f), slot_i(0)])
            .unwrap()
            .value,
        0
    );
    assert!(
        core.try_call("IsUnitIdType", &[slot_i(0x6866_6f6f)])
            .is_err(),
        "arity<2 具名拒"
    );

    // IsUnitDetected：位图注入面 + 实参 (unit, byte, -1) 步迹。
    core.unit_attrs_mut().enable_trace();
    core.unit_attrs_mut()
        .record_or_default_mut(u)
        .detected_players = 1 << 1;
    assert_eq!(
        core.try_call(
            "IsUnitDetected",
            &[slot_h(u), slot_h(PLAYER_HANDLE_BASE + 1)]
        )
        .unwrap()
        .value,
        1
    );
    let detect = core.unit_attrs_mut().take_trace();
    let d = detect
        .iter()
        .find(|s| s.site == "detect_core")
        .expect("detect_core 步迹");
    assert_eq!(d.args, vec![1, (-1i32) as u32]);

    // IsUnitMasked：默认黑掩 → masked；可见位图置位 → 非 masked。
    assert_eq!(
        core.try_call("IsUnitMasked", &[slot_h(u), slot_h(p0)])
            .unwrap()
            .value,
        1
    );
    let idx = 32 * core.camera_fog_mut().fog_map.stride + 32;
    core.camera_fog_mut().fog_map.visible_plane[idx] |= 1;
    assert_eq!(
        core.try_call("IsUnitMasked", &[slot_h(u), slot_h(p0)])
            .unwrap()
            .value,
        0
    );
    let fog_trace = core.unit_attrs_mut().take_trace();
    assert!(fog_trace.iter().any(|s| s.site == "fog_cell"));
    assert!(fog_trace.iter().any(|s| s.site == "fog_core"));

    // ── V3 GetFilterUnit 直取 ctx 槽 7；*Counted「上限→压槽→去重→inc→弹槽」序 ──
    assert_eq!(core.try_call("GetFilterUnit", &[]).unwrap().value, 0);
    core.unit_attrs_mut().ctx_push(CTX_FILTER_SLOT, u);
    assert_eq!(core.try_call("GetFilterUnit", &[]).unwrap().value, u);
    core.unit_attrs_mut().ctx_pop(CTX_FILTER_SLOT, true);
    assert_eq!(core.try_call("GetFilterUnit", &[]).unwrap().value, 0);

    let g = core.try_call("CreateGroup", &[]).unwrap().value;
    let extra = [
        spawn_unit(&mut core, 0, 0x6866_6f6f, 10.0, 0.0),
        spawn_unit(&mut core, 0, 0x6866_6f6f, 0.0, 10.0),
    ];
    // cap=1：只入 1 名。
    core.try_call(
        "GroupEnumUnitsInRangeCounted",
        &[
            slot_h(g),
            slot_r(0.0),
            slot_r(0.0),
            slot_r(100.0),
            slot_h(0),
            slot_i(1),
        ],
    )
    .unwrap();
    let after_cap = core.groups().get(&g).unwrap().members.clone();
    assert_eq!(after_cap.len(), 1, "cap=1 仅一名");
    let first = after_cap[0];
    // cap=-1：不限；已入组者去重不计，补入其余 2 名 → 3 名。
    core.try_call(
        "GroupEnumUnitsInRangeCounted",
        &[
            slot_h(g),
            slot_r(0.0),
            slot_r(0.0),
            slot_r(100.0),
            slot_h(0),
            slot_i(-1),
        ],
    )
    .unwrap();
    let members = core.groups().get(&g).unwrap().members.clone();
    assert_eq!(members.len(), 3, "去重后补入全部");
    assert!(members.contains(&first));
    assert!(members.contains(&u));
    assert!(extra.iter().all(|h| members.contains(h)));
    // 枚举完槽 7 已弹空。
    assert_eq!(core.try_call("GetFilterUnit", &[]).unwrap().value, 0);
    // cap=0 不限：新组一次入全。
    let g2 = core.try_call("CreateGroup", &[]).unwrap().value;
    core.try_call(
        "GroupEnumUnitsInRangeCounted",
        &[
            slot_h(g2),
            slot_r(0.0),
            slot_r(0.0),
            slot_r(100.0),
            slot_h(0),
            slot_i(0),
        ],
    )
    .unwrap();
    assert_eq!(
        core.groups().get(&g2).unwrap().members.len(),
        3,
        "cap=0 不限"
    );

    // ── V4 伤害包 +0x14=1<<(dt&31) / +0x20 攻击型回填；延迟分流 ──
    let mut core = TickExecCore::new();
    let u = spawn_unit(&mut core, 0, 0x6866_6f6f, 0.0, 0.0);
    let u2 = spawn_unit(&mut core, 1, 0x6866_6f6f, 10.0, 0.0);
    core.unit_attrs_mut().enable_trace();
    assert_eq!(
        core.try_call(
            "UnitDamageTarget",
            &[
                slot_h(u),
                slot_h(u2),
                slot_r(15.0),
                slot_b(true),
                slot_b(false),
                slot_h(1),
                slot_h(4),
                slot_h(0)
            ],
        )
        .unwrap()
        .value,
        1
    );
    let pkt = core
        .unit_attrs_mut()
        .take_trace()
        .into_iter()
        .find(|s| s.site == "vt_120" && s.this_handle == u2)
        .expect("vt_120 伤害包");
    assert_eq!(pkt.args[4], 0x10, "+0x14 dt 位掩码=1<<4");
    assert_eq!(pkt.args[5], 1, "+0x20 攻击型回填");
    // delay>0 → 延迟；0/负 → 即时；NaN（comiss 无序）→ 延迟。
    let point = |core: &mut TickExecCore, delay: f32| {
        core.try_call(
            "UnitDamagePoint",
            &[
                slot_h(u),
                slot_r(delay),
                slot_r(100.0),
                slot_r(10.0),
                slot_r(20.0),
                slot_r(25.0),
                slot_b(true),
                slot_b(false),
                slot_h(1),
                slot_h(4),
                slot_h(0),
            ],
        )
        .unwrap()
        .value
    };
    assert_eq!(point(&mut core, 0.0), 1);
    assert_eq!(point(&mut core, -1.0), 1);
    assert_eq!(point(&mut core, 0.5), 1);
    assert_eq!(point(&mut core, f32::NAN), 1);
    let events: Vec<(f32, bool)> = core
        .unit_attrs()
        .events
        .iter()
        .filter_map(|e| match e {
            UnitBoundaryEvent::DamagePoint {
                unit,
                deferred,
                delay,
                ..
            } if *unit == u => Some((*delay, *deferred)),
            _ => None,
        })
        .collect();
    // 即时分支事件恒记 delay=0（延迟字段只在延迟核保留原值）→ 0/-1 两例均即时。
    assert_eq!(
        events.iter().filter(|(_, deferred)| !deferred).count(),
        2,
        "delay=0 与负延迟均即时"
    );
    assert!(events.contains(&(0.5, true)), "正延迟延迟核");
    assert!(
        events.iter().any(|&(d, deferred)| d.is_nan() && deferred),
        "NaN 无序比较→延迟核（摘要 emu 真字节）"
    );

    // ── V5 ShowUnit 两趟槽序；隐藏仅 vt+0x84 ──
    let mut core = TickExecCore::new();
    let u = spawn_unit(&mut core, 0, 0x6866_6f6f, 0.0, 0.0);
    core.unit_attrs_mut().record_or_default_mut(u).show_elements = vec![7, 8];
    core.unit_attrs_mut()
        .record_or_default_mut(u)
        .show_registry_elements = vec![9];
    core.unit_attrs_mut().enable_trace();
    core.try_call("ShowUnit", &[slot_h(u), slot_b(true)])
        .unwrap();
    let show = core.unit_attrs_mut().take_trace();
    let sites: Vec<&str> = show.iter().map(|s| s.site).collect();
    assert_eq!(
        sites,
        vec![
            "gate_tag",
            "show_collect",
            "vt_d0",
            "vt_d0",
            "vt_80",
            "show_registry",
            "vt_d0",
            "show_release"
        ]
    );
    assert_eq!(show[2].args, vec![7, 1]);
    assert_eq!(show[3].args, vec![8, 1]);
    assert_eq!(show[6].args, vec![9, 0]);
    assert_eq!(show[7].args, vec![0x6fb8_30b4, (-2i32) as u32, 0]);
    assert_eq!(core.unit_attrs_mut().take_trace().len(), 0);
    core.try_call("ShowUnit", &[slot_h(u), slot_b(false)])
        .unwrap();
    let hide = core.unit_attrs_mut().take_trace();
    assert_eq!(
        hide.iter().map(|s| s.site).collect::<Vec<_>>(),
        vec!["gate_tag", "vt_84"]
    );

    // GetUnitRallyUnit 走 ctx 对象表（注册句柄），不借槽 7。
    core.unit_attrs_mut().record_or_default_mut(u).rally_unit = Some(0x51);
    core.unit_attrs_mut().ctx_push(CTX_FILTER_SLOT, 0x777);
    let rally = core
        .try_call("GetUnitRallyUnit", &[slot_h(u)])
        .unwrap()
        .value;
    assert_ne!(rally, 0x777);
    assert_eq!(
        core.unit_attrs_mut().ctx_top(CTX_FILTER_SLOT),
        0x777,
        "槽 7 未被集结链改写"
    );
    let rally_trace = core.unit_attrs_mut().take_trace();
    for site in ["rally_key", "rally_obj", "rally_ref", "rally_valid"] {
        assert!(rally_trace.iter().any(|s| s.site == site), "缺 {site}");
    }
    assert!(rally_trace
        .iter()
        .any(|s| s.target_va == unit_attrs_va::CTX_GET));

    // ── V6 池加权首过阈 / -1 回退首项 / 空池；迷雾核拼字三态 ──
    let mut ps = UnitAttrState::default();
    let entries = [(10, 0.25_f32), (20, 0.25), (30, 0.5)];
    assert_eq!(
        pool_events::place_random_select(&mut ps, 1, &entries, 0.0),
        10
    );
    assert_eq!(
        pool_events::place_random_select(&mut ps, 1, &entries, 0.25),
        20
    );
    assert_eq!(
        pool_events::place_random_select(&mut ps, 1, &entries, 0.9),
        30
    );
    assert_eq!(
        pool_events::place_random_select(&mut ps, 1, &entries, -1.0),
        10
    );
    let neg = [(-1, 1.0_f32)];
    assert_eq!(pool_events::place_random_select(&mut ps, 1, &neg, 0.0), -1);
    assert_eq!(pool_events::place_random_select(&mut ps, 1, &[], 0.0), 0);

    let fog = FogOfWarGrid::new_default();
    assert_eq!(fog.eval_state_words(0, 0xffff, 1), 1, "黑掩→MASKED");
    assert_eq!(fog.eval_state_words(1, 0xffff, 1), 4, "可见位→VISIBLE");
    assert_eq!(fog.eval_state_words(0, 0xfffe, 1), 2, "掩位清→FOGGED");
    assert_eq!(
        fog.eval_state_words(0, 0xffff, 0x8000),
        4,
        "中立槽 0xf000 哨兵恒可见"
    );
    assert_eq!(
        fog.eval_state_words(0, 0xf000, 1),
        2,
        "masked_word & 0x0fff（高半字节丢弃）"
    );
}

/// 140 名 JASS 桥全覆遍历：逐一调用无 Panic、无 TableUnsupported 兜底。
#[test]
fn all_140_unit_attrs_natives_armed_on_bridge() {
    let mut core = TickExecCore::new();
    let mut armed_ok = 0usize;
    let mut armed_reject = 0usize;
    for spec in UNIT_ATTRS_NATIVES {
        match core.try_call(spec.name, &[]) {
            Ok(_) => armed_ok += 1,
            Err(e) => {
                assert_ne!(
                    e.what, "表项在 NATIVE_TABLE 但未接桥实现（待按契约分批实装）",
                    "{} 意外落入兜底 TableUnsupported",
                    spec.name
                );
                armed_reject += 1;
            }
        }
    }
    assert_eq!(armed_ok + armed_reject, 140);
    // 空参仅 IsUnitIdType 为深体 ArmedReject，其余 139 名（含 UnitResetCooldown）均空参 ArmedOk。
    assert_eq!(armed_ok, 139);
    assert_eq!(armed_reject, 1);
    // 确认 appearance / predicates 静态辅助常量对齐。
    assert_eq!(appearance::pack_argb_clamped(-1, 300, 256, 0), 0x0000_ffff);
    assert_eq!(predicates::resolve_mutable_unit_type_mask(11), None);
    assert_eq!(predicates::resolve_mutable_unit_type_mask(15), Some(0x8));
    assert_eq!(predicates::resolve_mutable_unit_type_mask(20), Some(0x800));
}
