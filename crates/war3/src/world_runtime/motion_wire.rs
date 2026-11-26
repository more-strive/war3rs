//! 运动链装配期挂接（对局线整合窗，2026-11-26；纯消费零新取证）。
//!
//! 消费 E-0250 消费注记四「登记给整合窗」：世界单位集（脚本序活性集
//! 〔`TickExecCore::units` 非 removed 行——E-0253 U-B6 落世界站〕）成员在链侧
//! 观测到它的同一站进入 [`super::motion_chain::UnitCommandRuntime`]，对局入口
//! 不靠手工挂接。对账幂等：已在链内的单位不重挂（`attach_unit` 是整体覆写）。
//!
//! # 挂接输入与出处（任务记录 `.zcode/plans/battle-motion-wire-20261126.md` §3）
//!
//! | 输入 | 出处 | 性质 |
//! |---|---|---|
//! | 位置 | 单位记录 `x/y`＝CreateUnit 实参（E-0250 C1 契约级；E-0253 U-B6） | 放置事实；提供者初始锚的引擎写方未证 |
//! | 速度 | 对象库 `umvs`（E-0229 事实W-1 `umvs→spd/UnitBalance/int`；E-0250 事实C） | 标准值＋会话 `.w3u` 覆盖；钳制对＝运行期值未证，不施加 |
//! | 订单掩码 | 引擎门 `[unit+0x1e0]&[unit+0x1dc]!=0xffffffff` 的初值无登记事实 | **工程承载**（见下） |
//! | 死亡旗 | `[unit+0x5c]` bit8＝死亡门（E-0250 事实K）；初值无登记事实 | 取产品承载面 `UnitRecord::flags_5c` 现值 |
//! | 地图域下界 | `[Agile+0x6c/0x70]` 取值来源未证（E-0250 事实L/Q 读点） | 不填；产品缺省＝占位，审计行明示 |
//!
//! # 工程承载（不是引擎值）
//!
//! - 订单掩码：产品的 `UnitOrderMasks` 只有「门关」（`Default`，引擎关断位形）
//!   与「开门」两种位形。可移动单位（`umvs>0`）给开门位形，其余（不可移动／
//!   速度未解）给产品既有的关断位形——移动订单对无移动能力单位的拒码
//!   （`0xdd`）与引擎同向，但依据是工程判断。
//! - 单位身份＝落世界实体锚 `EntityId::get()`（与选择快照→CGroup 广播的成员
//!   键同一键空间）。
//!
//! # 边界（勿越）
//!
//! 1. 不供给地图域下界、不供给域面、不改 cell 组（缺省＝静态初值）。
//! 2. 只管挂接面自己挂进去的单位：链内其它行（宿主／测试手工挂接）不重挂、
//!   不移除，只在审计里计数。
//! 3. 死亡不在本面：脚本单位记录面没有死亡标记，`remove_unit` 的死亡触发站
//!   无从观测（E-0264 停单承载只接「移除」一支）。

use std::collections::{BTreeMap, BTreeSet};

use crate::objdata::W3uFile;
use crate::objdb::{FieldValue, UnitObjDb};
use crate::script_runtime::tick_exec::{TickExecCore, UnitRecord};
use crate::world_entities::EntityId;

use super::motion_chain::{MotionChainCells, UnitCommandRuntime};
use super::unit_orders::{CUnitOrderRecord, UnitOrderMasks};

/// 对象库字段键 `umvs`（UnitBalance 移动速度；MetaData 键＝JASS 四字面量位型，
/// 小端字节序展开——E-0229 事实W-1／E-0250 事实C）。
pub const FIELD_UMVS: u32 = u32::from_le_bytes(*b"umvs");

/// `umvs` 所在标准带（E-0229 事实W-1：`umvs→spd/UnitBalance/int`）。
const BAND_UMVS: &str = "UnitBalance";

/// 工程承载的订单接收门开门位形（**非引擎值**；模块头「工程承载」）。
pub const ENGINEERING_OPEN_MASKS: UnitOrderMasks = UnitOrderMasks {
    mask_1dc: 1,
    mask_1e0: 1,
};

/// 一次对账的增量。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WireDelta {
    /// 本次新挂入运动链的单位数。
    pub attached: usize,
    /// 本次经 E-0264 停单承载移除的单位数。
    pub removed: usize,
    /// 本次速度回填的单位数（对象库供给晚于挂接）。
    pub speed_backfilled: usize,
}

/// 挂接面累计计数（审计）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WireTotals {
    /// 累计挂入。
    pub attached: usize,
    /// 累计移除。
    pub removed: usize,
    /// 累计速度回填。
    pub speed_backfilled: usize,
}

/// 单位速度表（对象 id＝fourCC big-endian 字节→`umvs`）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitSpeedTable {
    speeds: BTreeMap<[u8; 4], f32>,
    /// 会话对象档里对 `umvs` 实际施加覆盖的记录数。
    map_overrides: usize,
}

fn id4(key: &[u8]) -> [u8; 4] {
    let mut out = [0u8; 4];
    for (i, b) in key.iter().take(4).enumerate() {
        out[i] = *b;
    }
    out
}

impl UnitSpeedTable {
    /// 从对象库装配：标准带全量行（`standard_field`）＋会话对象档 `.w3u` 的
    /// 原版表／修改表记录（`effective_field`＝标准值→地图修改 last-wins，
    /// E-0229 事实X-1/U-1；自定义对象继承基行）。未写格与不可解对象不入表。
    pub fn from_objdb(db: &UnitObjDb, map: Option<&W3uFile>) -> Self {
        let mut speeds = BTreeMap::new();
        if let Some(band) = db.band(BAND_UMVS) {
            for key in band.row_keys() {
                if let Ok(v) = db.standard_field(key, FIELD_UMVS) {
                    if let Some(speed) = field_speed(&v) {
                        speeds.insert(id4(key), speed);
                    }
                }
            }
        }
        let mut map_overrides = 0;
        if let Some(map) = map {
            // 记录键字节＝fourCC 字面字节（原版表=obj_id、修改表=level；
            // `effective_field` 的同形寻址）。
            let ids = map
                .original
                .iter()
                .map(|r| r.obj_id.to_le_bytes())
                .chain(map.custom.iter().map(|r| r.level.to_le_bytes()));
            for id in ids {
                let Ok(eff) = db.effective_field(&id, FIELD_UMVS, map) else {
                    continue;
                };
                if eff.applied.is_some() {
                    map_overrides += 1;
                }
                match field_speed(&eff.value) {
                    Some(speed) => {
                        speeds.insert(id, speed);
                    }
                    None => {
                        speeds.remove(&id);
                    }
                }
            }
        }
        UnitSpeedTable {
            speeds,
            map_overrides,
        }
    }

    /// 单位类型的移动速度（`umvs`；表内无行=None）。
    pub fn speed(&self, unit_type: i32) -> Option<f32> {
        self.speeds.get(&unit_type.to_be_bytes()).copied()
    }

    /// 表内类型数。
    pub fn len(&self) -> usize {
        self.speeds.len()
    }

    /// 是否为空表（对象库未供给）。
    pub fn is_empty(&self) -> bool {
        self.speeds.is_empty()
    }

    /// 会话对象档对 `umvs` 实际施加覆盖的记录数。
    pub fn map_overrides(&self) -> usize {
        self.map_overrides
    }
}

/// 字段值→速度（int／real；未写格与串=None）。
fn field_speed(v: &FieldValue) -> Option<f32> {
    match v {
        FieldValue::Int(i) => Some(*i as f32),
        FieldValue::Real(f) => Some(*f),
        _ => None,
    }
}

/// 挂接面自挂的一行（键＝实体锚）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct WiredUnit {
    /// JASS 单位句柄（审计）。
    handle: i32,
    /// 挂接时速度是否已解（未解者后续对象库到位时回填）。
    speed_resolved: bool,
}

/// 装配期挂接状态（链侧持有：速度表＋自挂账＋累计计数）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MotionWireState {
    speeds: UnitSpeedTable,
    wired: BTreeMap<u32, WiredUnit>,
    totals: WireTotals,
}

impl MotionWireState {
    /// 装入速度表（对象库供给站）。
    pub fn install_speeds(&mut self, speeds: UnitSpeedTable) {
        self.speeds = speeds;
    }
}

/// 订单接收门位形（工程承载，模块头）：可移动＝开门，其余＝关断。
fn masks_for(speed: Option<f32>) -> UnitOrderMasks {
    match speed {
        Some(s) if s > 0.0 => ENGINEERING_OPEN_MASKS,
        _ => UnitOrderMasks::default(),
    }
}

/// 单位在链内是否「未动过」（记录缺省且静止）——重挂无损的判据。
fn pristine(rt: &UnitCommandRuntime, unit: u32) -> bool {
    rt.order_of(unit)
        .is_some_and(|o| *o == CUnitOrderRecord::default())
        && rt.velocity(unit) == Some([0.0, 0.0])
}

/// 对账：世界单位集（脚本序活性集）⇄ 运动链。
///
/// - 活性单位不在链内→`attach_unit`（位置＝放置事实、速度＝`umvs`、掩码与
///   死亡旗见模块头）；
/// - 挂接面自挂、速度当时未解的单位，对象库到位后回填（未动过的可移动单位
///   重挂换开门位形，其余只改速度）；
/// - 挂接面自挂、现已不在活性集的单位→`remove_unit`（E-0264 停单承载）。
///
/// 幂等；无车道单位集变化时零效果。
pub fn reconcile(
    rt: &mut UnitCommandRuntime,
    state: &mut MotionWireState,
    core: &TickExecCore,
) -> WireDelta {
    let mut delta = WireDelta::default();
    let in_chain: BTreeMap<u32, (f32, bool)> = rt
        .unit_rows()
        .map(|(unit, speed, removed)| (unit, (speed, removed)))
        .collect();
    let mut active: Vec<(u32, i32, &UnitRecord)> = Vec::new();
    for (&handle, rec) in core.units() {
        if rec.removed {
            continue;
        }
        let Some(key) = core.world_entity_of(handle).map(EntityId::get) else {
            continue;
        };
        active.push((key, handle, rec));
    }
    for &(key, handle, rec) in &active {
        let speed = state.speeds.speed(rec.unit_id);
        match in_chain.get(&key) {
            None => {
                rt.attach_unit(
                    key,
                    masks_for(speed),
                    rec.flags_5c,
                    speed.unwrap_or(0.0),
                    rec.x,
                    rec.y,
                );
                state.wired.insert(
                    key,
                    WiredUnit {
                        handle,
                        speed_resolved: speed.is_some(),
                    },
                );
                delta.attached += 1;
            }
            Some(_) => {
                let Some(wired) = state.wired.get_mut(&key) else {
                    continue;
                };
                if wired.speed_resolved {
                    continue;
                }
                let Some(speed) = speed else {
                    continue;
                };
                wired.speed_resolved = true;
                if speed > 0.0 && pristine(rt, key) {
                    rt.attach_unit(
                        key,
                        ENGINEERING_OPEN_MASKS,
                        rec.flags_5c,
                        speed,
                        rec.x,
                        rec.y,
                    );
                } else {
                    rt.set_unit_speed(key, speed);
                }
                delta.speed_backfilled += 1;
            }
        }
    }
    let active_keys: BTreeSet<u32> = active.iter().map(|(k, _, _)| *k).collect();
    let gone: Vec<u32> = state
        .wired
        .keys()
        .copied()
        .filter(|k| !active_keys.contains(k))
        .collect();
    for key in gone {
        if in_chain.get(&key).is_some_and(|(_, removed)| !removed) {
            rt.remove_unit(key);
            delta.removed += 1;
        }
        state.wired.remove(&key);
    }
    state.totals.attached += delta.attached;
    state.totals.removed += delta.removed;
    state.totals.speed_backfilled += delta.speed_backfilled;
    delta
}

/// 装配期挂接审计（对局入口审计面的数据形；行文本见 [`audit_lines`]）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotionWireAudit {
    /// 世界单位集（脚本序活性集）单位数。
    pub world_units: usize,
    /// 世界里可移动单位数（`umvs>0`；对象库未供给时恒 0）。
    pub world_movable: usize,
    /// 运动链里单位数（已挂接、未移除；含宿主手工挂入的行）。
    pub chain_units: usize,
    /// 运动链里可移动单位数（速度>0）。
    pub chain_movable: usize,
    /// 对象库速度表是否已供给。
    pub speed_source: bool,
    /// 速度表类型数。
    pub speed_types: usize,
    /// 会话对象档对 `umvs` 施加覆盖的记录数。
    pub map_overrides: usize,
    /// 世界单位集里速度未解（对象库无行）的单位数。
    pub speed_unresolved: usize,
    /// 链内不属挂接面自挂的行数（宿主／测试手工挂接）。
    pub foreign_in_chain: usize,
    /// 运动域面是否在场。
    pub domain_face: bool,
    /// 地图域下界现值（`MotionChainCells::map_lo_x/y`）。
    pub map_lo: [f32; 2],
    /// 地图域下界是否为占位（＝产品缺省 `(0,0)`，未供给）。
    pub map_lo_placeholder: bool,
    /// 累计挂入／移除／速度回填。
    pub totals: WireTotals,
}

/// 装配期挂接审计（纯读；车道未装＝世界侧读数 0）。
pub fn audit(
    rt: &UnitCommandRuntime,
    state: &MotionWireState,
    core: Option<&TickExecCore>,
) -> MotionWireAudit {
    let mut world_units = 0;
    let mut world_movable = 0;
    let mut speed_unresolved = 0;
    if let Some(core) = core {
        for rec in core.units().values() {
            if rec.removed {
                continue;
            }
            world_units += 1;
            match state.speeds.speed(rec.unit_id) {
                Some(s) if s > 0.0 => world_movable += 1,
                Some(_) => {}
                None => speed_unresolved += 1,
            }
        }
    }
    let mut chain_units = 0;
    let mut chain_movable = 0;
    for (_, speed, removed) in rt.unit_rows() {
        if removed {
            continue;
        }
        chain_units += 1;
        if speed > 0.0 {
            chain_movable += 1;
        }
    }
    let cells: MotionChainCells = *rt.cells();
    MotionWireAudit {
        world_units,
        world_movable,
        chain_units,
        chain_movable,
        speed_source: !state.speeds.is_empty(),
        speed_types: state.speeds.len(),
        map_overrides: state.speeds.map_overrides(),
        speed_unresolved,
        foreign_in_chain: chain_units.saturating_sub(state.wired.len()),
        domain_face: rt.domain_face_present(),
        map_lo_placeholder: cells.map_lo_x == 0.0 && cells.map_lo_y == 0.0,
        map_lo: [cells.map_lo_x, cells.map_lo_y],
        totals: state.totals,
    }
}

/// 审计两行（LF 分隔、无尾换行）：首行单位数两两相等即覆盖完整；次行地图域
/// 下界——未供给时明示占位，负坐标目标会被钳到 0。
pub fn audit_lines(a: &MotionWireAudit) -> String {
    let speed_source = if a.speed_source {
        format!("umvs({}+{})", a.speed_types, a.map_overrides)
    } else {
        "未供给".to_string()
    };
    let line1 = format!(
        "motion-wire world_units={} world_movable={} chain_units={} chain_movable={} \
         speed_source={} speed_unresolved={} foreign_in_chain={} domain_face={} \
         attached={} removed={} speed_backfilled={}",
        a.world_units,
        a.world_movable,
        a.chain_units,
        a.chain_movable,
        speed_source,
        a.speed_unresolved,
        a.foreign_in_chain,
        if a.domain_face { "在场" } else { "缺席" },
        a.totals.attached,
        a.totals.removed,
        a.totals.speed_backfilled,
    );
    let line2 = if a.map_lo_placeholder {
        "motion-wire map_lo=(0,0) 占位：地图域下界 [Agile+0x6c/0x70] 未供给（产品缺省 0）\
         ——负坐标目标被钳到 0，不是引擎值（E-0250 消费注记五）"
            .to_string()
    } else {
        format!(
            "motion-wire map_lo=({},{}) 已供给（宿主显式给值；来源不在本面登记）",
            a.map_lo[0], a.map_lo[1]
        )
    };
    format!("{line1}\n{line2}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_policy_is_engineering_not_engine_value() {
        // 可移动＝开门位形；不可移动／速度未解＝产品既有的关断位形。
        assert_eq!(masks_for(Some(190.0)), ENGINEERING_OPEN_MASKS);
        assert_eq!(masks_for(Some(0.0)), UnitOrderMasks::default());
        assert_eq!(masks_for(None), UnitOrderMasks::default());
        assert_ne!(
            ENGINEERING_OPEN_MASKS.mask_1dc & ENGINEERING_OPEN_MASKS.mask_1e0,
            0xffff_ffff,
            "开门位形可过门"
        );
    }

    #[test]
    fn audit_lines_show_counts_and_placeholder() {
        let a = MotionWireAudit {
            world_units: 59,
            world_movable: 38,
            chain_units: 59,
            chain_movable: 38,
            speed_source: true,
            speed_types: 1323,
            map_overrides: 0,
            speed_unresolved: 0,
            foreign_in_chain: 0,
            domain_face: false,
            map_lo: [0.0, 0.0],
            map_lo_placeholder: true,
            totals: WireTotals {
                attached: 59,
                removed: 0,
                speed_backfilled: 0,
            },
        };
        let text = audit_lines(&a);
        let mut lines = text.lines();
        let l1 = lines.next().unwrap();
        assert!(l1.contains("world_units=59 world_movable=38 chain_units=59 chain_movable=38"));
        assert!(l1.contains("speed_source=umvs(1323+0)"));
        assert!(l1.contains("domain_face=缺席"));
        let l2 = lines.next().unwrap();
        assert!(l2.contains("map_lo=(0,0) 占位"), "{l2}");
        assert!(l2.contains("负坐标目标被钳到 0"), "{l2}");
        assert!(lines.next().is_none(), "恰两行");
    }

    #[test]
    fn audit_lines_flip_when_map_lo_supplied() {
        let mut a = MotionWireAudit {
            world_units: 0,
            world_movable: 0,
            chain_units: 0,
            chain_movable: 0,
            speed_source: false,
            speed_types: 0,
            map_overrides: 0,
            speed_unresolved: 0,
            foreign_in_chain: 0,
            domain_face: false,
            map_lo: [-12544.0, -6400.0],
            map_lo_placeholder: false,
            totals: WireTotals::default(),
        };
        a.map_lo_placeholder = false;
        let text = audit_lines(&a);
        let l2 = text.lines().nth(1).unwrap();
        assert!(l2.contains("map_lo=(-12544,-6400) 已供给"), "{l2}");
        assert!(!l2.contains("占位"), "{l2}");
    }

    #[test]
    fn speed_table_is_empty_without_object_db() {
        // 空表（对象库未供给）：一切类型速度未解。
        let t = UnitSpeedTable::default();
        assert!(t.is_empty());
        assert_eq!(t.speed(0x6866_6f6f), None);
    }

    #[test]
    fn audit_without_lane_is_all_zero_with_placeholder() {
        // 车道未装：世界侧 0、链侧 0、速度源未供给、地图域下界＝占位。
        let rt = UnitCommandRuntime::new();
        let state = MotionWireState::default();
        let a = audit(&rt, &state, None);
        assert_eq!(a.world_units, 0);
        assert_eq!(a.chain_units, 0);
        assert!(!a.speed_source);
        assert!(a.map_lo_placeholder);
        assert_eq!(a.map_lo, [0.0, 0.0]);
        assert!(!a.domain_face);
    }

    #[test]
    fn map_lo_placeholder_flips_once_supplied() {
        // 宿主经 cell 组给了下界 → 审计翻「已供给」。
        let mut rt = UnitCommandRuntime::new();
        let mut cells = MotionChainCells::default();
        cells.map_lo_x = -12544.0;
        rt.set_cells(cells);
        let a = audit(&rt, &MotionWireState::default(), None);
        assert!(!a.map_lo_placeholder);
        assert_eq!(a.map_lo[0], -12544.0);
    }
}
