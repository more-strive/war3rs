//! 运动链装配期挂接（对局线整合窗，2026-11-26；E-0250 增补五 C13「挂接输入
//! 对照」与 C11 地图域对账供给，2026-11-30 B4 写码窗；E-0250 增补六 C20／C22
//! ——单位行走链并行挂接、钳制后写回、位置读穿，2026-12-01 B6 写码窗；纯消费
//! 零新取证）。
//!
//! 消费 E-0250 消费注记四「登记给整合窗」：世界单位集（脚本序活性集
//! 〔`TickExecCore::units` 非 removed 行——E-0253 U-B6 落世界站〕）成员在链侧
//! 观测到它的同一站进入 [`super::motion_chain::UnitCommandRuntime`]，对局入口
//! 不靠手工挂接。对账幂等：已在链内的单位不重挂（`attach_unit` 是整体覆写）。
//!
//! # 挂接输入→引擎读点对照（E-0250 增补五事实 AB 对照表；asm 权威）
//!
//! | 输入 | 本面的输入 | 引擎侧读点 | 性质 |
//! |---|---|---|---|
//! | 位置 | 单位记录 `x/y`＝CreateUnit 实参，挂接时过地图域钳制（[`UnitCommandRuntime::placement_clamp`]）；**钳制后终值写回单位记录**（增补六 C22——第⑤步） | 放置体 `[unit vt+0xd8]`＝`FUN_6f635de0`：①地图域钳制→②邻位搜索→③碰撞调整→④写 provider→⑤终值写回描述块 | **输入同源**；落①⑤——②邻位搜索单位支／③足迹格架吸附未取证不落（增补六 C22） |
//! | 速度 | 对象库 `umvs`（E-0229 事实W-1 `umvs→spd/UnitBalance/int`；E-0250 事实C） | 类型表项→描述块 +0x154→`[unit+0xe4]`；运行期「当前移速」走 `[unit+0x1ec]` 子对象 | **数据同源**（SLK→类型表项的列映射未闭合）；运行期钳制对不施加 |
//! | 订单掩码 | 工程承载（见下） | `+0x1dc/+0x1e0`＝句柄对，构造 −1/−1——**引擎创建时为门关**；运行期赋值站未定界 | **工程承载**（引擎无「掩码」；开门位形不是引擎值） |
//! | 死亡旗 | `UnitRecord::flags_5c` 现值（缺省 0） | 死亡门位 `[unit+0x5c]` bit8 构造 0；创建核心 2 条＋初始化器 11 条写均不触 | **bit8 初值同源（＝0）**；其余位依类型记录与创建旗，未逐位落 |
//! | 地图域矩形 | 会话地形（宽高＋w3e 头部原点）→地形点表首／末记录角坐标（[`supply_map_domain`]） | `T(首记录角坐标)`／`T(末记录角坐标)`，`T(n)=128·(n−256)`；Booty Bay `(−12544,−6400)…(12032,5888)` | **同源**（C11；对账式供给） |
//!
//! # 工程承载（不是引擎值）
//!
//! - 订单掩码：产品的 `UnitOrderMasks` 只有「门关」（`Default`，引擎关断位形）
//!   与「开门」两种位形。可移动单位（`umvs>0`）给开门位形，其余（不可移动／
//!   速度未解）给产品既有的关断位形——移动订单对无移动能力单位的拒码
//!   （`0xdd`）与引擎同向，但依据是工程判断；引擎在创建时不写「掩码」，写
//!   的是空句柄对（门关）。
//! - 单位身份＝落世界实体锚 `EntityId::get()`（与选择快照→CGroup 广播的成员
//!   键同一键空间）。
//!
//! # 边界（勿越）
//!
//! 1. 地图域矩形经 [`supply_map_domain`] 对账式供给（只写矩形四字段；地形
//!    缺席＝无 w3e／原点缺席／零尺寸时不写，审计行明示未供给）；不供给域面、
//!    不改其余 cell（缺省＝静态初值）。
//! 2. 只管挂接面自己挂进去的单位：链内其它行（宿主／测试手工挂接）不重挂、
//!    不移除，只在审计里计数。
//! 3. 死亡不在本面：脚本单位记录面没有死亡标记，`remove_unit` 的死亡触发站
//!    无从观测（E-0264 停单承载只接「移除」一支）。
//! 4. 适用范围：弹道步进链的步进核＝**弹道／驱动体的运动步进**
//!    （[`super::motion_chain`] 模块头「适用范围」），不是引擎单位行走的还原
//!    口径；本面只管「世界单位进链」的挂接面。
//! 5. **单位行走链并行挂接**（增补六 C18..C22，[`super::motion_walk`]）：同一
//!    对账站把活性单位挂进 [`UnitWalkRuntime`]（挂接位＝同一钳制后放置位；
//!    速度＝同一 `umvs`；移除同摘），审计行报「世界里可移动／运动链里可移动
//!    ／行走链里可移动」三数与读穿两数。正式本地 GameReady 激活后的 0x11
//!    点单经受理与目标修正后走 [`super::motion_walk::UnitWalkRuntime::issue_move`]。
//!    其他宿主的点单缺省走弹道步进模型（既有 e2e 的精确目标吸附契约）。
//!    位置读穿（C20）：**接过行走订单的单位**由入口 `unit_position` 与脚本读侧
//!    （GetUnitX/Y/Loc、范围枚举、`world_state::script_units_face`，经
//!    `TickExecCore::unit_position`）读行走链 provider 现位；未接单单位一律回退
//!    放置事实（读数逐位不变）。

use std::collections::{BTreeMap, BTreeSet};

use crate::objdata::W3uFile;
use crate::objdb::{FieldValue, UnitObjDb};
use crate::script_runtime::tick_exec::TickExecCore;
use crate::world_entities::EntityId;

use super::motion_chain::{MotionChainCells, UnitCommandRuntime};
use super::motion_mapdomain::TerrainRectInput;
use super::motion_pathfind::{collision_to_radius90, movetp_mapping, path_block_mask_field};
use super::motion_walk::UnitWalkRuntime;
use super::unit_orders::{CUnitOrderRecord, UnitOrderMasks};

/// 对象库字段键 `umvs`（UnitBalance 移动速度；MetaData 键＝JASS 四字面量位型，
/// 小端字节序展开——E-0229 事实W-1／E-0250 事实C）。
pub const FIELD_UMVS: u32 = u32::from_le_bytes(*b"umvs");

/// `umvs` 所在标准带（E-0229 事实W-1：`umvs→spd/UnitBalance/int`）。
const BAND_UMVS: &str = "UnitBalance";
const FIELD_UMVT: u32 = u32::from_le_bytes(*b"umvt");
const FIELD_UCOL: u32 = u32::from_le_bytes(*b"ucol");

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
    /// 本次放置位钳制后写回单位记录的数（增补六 C22：CreateUnit 实参在地图域外）。
    pub writebacks: usize,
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
    /// 累计钳制后写回（增补六 C22）。
    pub writebacks: usize,
}

/// 单位速度表（对象 id＝fourCC big-endian 字节→`umvs`）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitSpeedTable {
    speeds: BTreeMap<[u8; 4], f32>,
    /// 会话对象档里对 `umvs` 实际施加覆盖的记录数。
    map_overrides: usize,
}

fn id4(obj_id: &[u8]) -> [u8; 4] {
    let mut out = [0u8; 4];
    for (i, b) in obj_id.iter().take(4).enumerate() {
        out[i] = *b;
    }
    out
}

fn map_unit_ids(map: &W3uFile) -> impl Iterator<Item = [u8; 4]> + '_ {
    // 原版表以 +0 为键，自定义表以 +4 为键（E-0229 X-1）。
    map.original
        .iter()
        .map(|r| r.obj_id.to_le_bytes())
        .chain(map.custom.iter().map(|r| r.level.to_le_bytes()))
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
            for id in map_unit_ids(map) {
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
    pathing_masks: BTreeMap<[u8; 4], u32>,
    collision_radii: BTreeMap<[u8; 4], f32>,
    attack_ranges: BTreeMap<[u8; 4], f32>,
    wired: BTreeMap<u32, WiredUnit>,
    totals: WireTotals,
}

impl MotionWireState {
    pub(crate) fn script_handle(&self, entity: u32) -> Option<i32> {
        self.wired.get(&entity).map(|unit| unit.handle)
    }

    /// 装入速度表（对象库供给站）。
    pub fn install_speeds(&mut self, speeds: UnitSpeedTable) {
        self.speeds = speeds;
    }

    /// 装配有效移动类型与碰撞半径（E-0250 C32）。
    pub(crate) fn install_pathing_fields(&mut self, db: &UnitObjDb, map: Option<&W3uFile>) {
        self.pathing_masks = pathing_field(db, map, "UnitData", FIELD_UMVT, block_mask);
        self.collision_radii = pathing_field(db, map, "UnitBalance", FIELD_UCOL, collision_radius);
    }

    pub(crate) fn install_attack_ranges(&mut self, db: &UnitObjDb, map: Option<&W3uFile>) {
        let standard = db.band("UnitWeapons").into_iter().flat_map(|band| band.row_keys()).map(id4);
        let ids: BTreeSet<_> = standard.chain(map.into_iter().flat_map(map_unit_ids)).collect();
        self.attack_ranges = ids.into_iter().filter_map(|id| {
            let key = match crate::objinfo::effective_weapon_slots(&id, db, map) {
                1 => u32::from_le_bytes(*b"ua1r"),
                2 => u32::from_le_bytes(*b"ua2r"),
                _ => return None,
            };
            let field = match map {
                Some(map) => db.effective_field(&id, key, map).ok()?.value,
                None => db.standard_field(&id, key).ok()?,
            };
            let range = match field {
                FieldValue::Int(value) => value as f32,
                FieldValue::Real(value) => value,
                _ => return None,
            };
            range.is_finite().then_some((id, range.max(32.0)))
        }).collect();
    }

    pub(crate) fn attack_range(&self, rawcode: i32) -> Option<f32> {
        self.attack_ranges.get(&rawcode.to_be_bytes()).copied()
    }

    /// 读取当前单位类型对应的 `CLrPath+0x9c` 入参。
    pub(crate) fn unit_pathing_mask(&self, core: &TickExecCore, unit: u32) -> Option<u32> {
        let rec = core.units().get(&self.wired.get(&unit)?.handle)?;
        if rec.removed {
            return None;
        }
        self.pathing_masks.get(&rec.unit_id.to_be_bytes()).copied()
    }
}

fn pathing_field<T>(
    db: &UnitObjDb,
    map: Option<&W3uFile>,
    band_name: &str,
    field_id: u32,
    decode: fn(&FieldValue) -> Option<T>,
) -> BTreeMap<[u8; 4], T> {
    let mut values = BTreeMap::new();
    if let Some(band) = db.band(band_name) {
        for key in band.row_keys() {
            if let Some(value) = db
                .standard_field(key, field_id)
                .ok()
                .as_ref()
                .and_then(decode)
            {
                values.insert(id4(key), value);
            }
        }
    }
    if let Some(map) = map {
        for id in map_unit_ids(map) {
            match db
                .effective_field(&id, field_id, map)
                .ok()
                .and_then(|field| decode(&field.value))
            {
                Some(value) => values.insert(id, value),
                None => values.remove(&id),
            };
        }
    }
    values
}

fn block_mask(field: &FieldValue) -> Option<u32> {
    let FieldValue::Str(value) = field else {
        return None;
    };
    let name = std::str::from_utf8(value).ok()?;
    Some(path_block_mask_field(movetp_mapping(name.trim()).1))
}

fn collision_radius(field: &FieldValue) -> Option<f32> {
    let FieldValue::Real(collision) = field else {
        return None;
    };
    // CUnit::vt+0x16c (FUN_6f676e70) applies the lower bound before FUN_6f03f100.
    Some(collision_to_radius90(collision.max(1.0)))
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

/// 地图域矩形对账供给（E-0250 增补五 C11／C13——「挂接时随同供给，对账式、
/// 不新增阶段」）：会话地形→地形点表首／末记录角坐标→矩形
/// （[`TerrainRectInput::rect`]）；与链内现值不同才写
/// （[`UnitCommandRuntime::set_map_domain`]，只写矩形四字段）。地形缺席（无
/// w3e／原点缺席／零尺寸）→不写、链内保持原值。返回是否写入。
pub fn supply_map_domain(rt: &mut UnitCommandRuntime, terrain: Option<TerrainRectInput>) -> bool {
    let Some(rect) = terrain.and_then(|t| t.rect()) else {
        return false;
    };
    if rt.map_domain() == Some(rect) {
        return false;
    }
    rt.set_map_domain(rect);
    true
}

/// 行走链的地图域矩形对账供给（增补六 C18/C20；矩形来源同
/// [`supply_map_domain`]——行走链以矩形四值为 provider 域与目标钳制域）。
pub fn supply_walk_map_domain(
    walk: &mut UnitWalkRuntime,
    terrain: Option<TerrainRectInput>,
) -> bool {
    let Some(rect) = terrain.and_then(|t| t.rect()) else {
        return false;
    };
    if walk.map_domain() == Some(rect) {
        return false;
    }
    walk.set_map_domain(rect);
    true
}

/// 对账：世界单位集（脚本序活性集）⇄ 运动链⇄单位行走链。
///
/// - 地图域矩形随同供给（[`supply_map_domain`]／[`supply_walk_map_domain`]）；
/// - 活性单位不在链内→`attach_unit`（位置＝放置事实过地图域钳制、速度＝
///   `umvs`、掩码与死亡旗见模块头对照表）＋并行挂入行走链
///   （[`UnitWalkRuntime::attach`]，挂接位＝同一钳制后放置位；速度同 `umvs`）；
/// - **放置链第⑤步终值写回**（增补六 C22）：钳制后坐标写回单位记录
///   （[`TickExecCore::write_back_unit_position`]）——放置后坐标才是单位位置的
///   来源；邻位搜索②／碰撞调整③未取证不落；
/// - 挂接面自挂、速度当时未解的单位，对象库到位后回填（未动过的可移动单位
///   重挂换开门位形，其余只改速度；行走链同步速度）；
/// - 挂接面自挂、现已不在活性集的单位→`remove_unit`（E-0264 停单承载）＋
///   行走链摘除。
///
/// 幂等；无车道单位集变化且矩形已在链内时零效果。`terrain`＝会话地形摘要
/// （宽高＋头部原点；无地形=None）。
pub fn reconcile(
    rt: &mut UnitCommandRuntime,
    state: &mut MotionWireState,
    core: &mut TickExecCore,
    terrain: Option<TerrainRectInput>,
    walk: &mut UnitWalkRuntime,
) -> WireDelta {
    supply_map_domain(rt, terrain);
    supply_walk_map_domain(walk, terrain);
    let mut delta = WireDelta::default();
    let in_chain: BTreeMap<u32, (f32, bool)> = rt
        .unit_rows()
        .map(|(unit, speed, removed)| (unit, (speed, removed)))
        .collect();
    // 活性集快照（值拷贝——第⑤步写回单位记录要 `&mut core`）。
    struct Active {
        key: u32,
        handle: i32,
        unit_id: i32,
        flags_5c: u32,
        xy: [f32; 2],
    }
    let mut active: Vec<Active> = Vec::new();
    for (&handle, rec) in core.units() {
        if rec.removed {
            continue;
        }
        let Some(key) = core.world_entity_of(handle).map(EntityId::get) else {
            continue;
        };
        active.push(Active {
            key,
            handle,
            unit_id: rec.unit_id,
            flags_5c: rec.flags_5c,
            xy: [rec.x, rec.y],
        });
    }
    for a in &active {
        let key = a.key;
        let speed = state.speeds.speed(a.unit_id);
        let collision_radius = state.collision_radii.get(&a.unit_id.to_be_bytes()).copied();
        // 放置体第①步：地图域钳制（增补五事实 AB；②邻位搜索／③碰撞调整未取证）。
        let pos = rt.placement_clamp(a.xy);
        // 放置体第⑤步：终值写回描述块（增补六事实 AL／C22）。
        if pos != a.xy {
            core.write_back_unit_position(a.handle, pos);
            delta.writebacks += 1;
        }
        match in_chain.get(&key) {
            None => {
                rt.attach_unit(
                    key,
                    masks_for(speed),
                    a.flags_5c,
                    speed.unwrap_or(0.0),
                    pos[0],
                    pos[1],
                );
                // 行走链并行挂接（挂接位＝同一钳制后放置位；provider 域）。
                walk.attach(key, pos);
                walk.set_unit_speed(key, speed.unwrap_or(0.0));
                walk.set_collision_radius(key, collision_radius);
                state.wired.insert(
                    key,
                    WiredUnit {
                        handle: a.handle,
                        speed_resolved: speed.is_some(),
                    },
                );
                delta.attached += 1;
            }
            Some(_) => {
                let Some(wired) = state.wired.get_mut(&key) else {
                    continue;
                };
                walk.set_collision_radius(key, collision_radius);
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
                        a.flags_5c,
                        speed,
                        pos[0],
                        pos[1],
                    );
                } else {
                    rt.set_unit_speed(key, speed);
                }
                walk.set_unit_speed(key, speed);
                delta.speed_backfilled += 1;
            }
        }
    }
    let active_keys: BTreeSet<u32> = active.iter().map(|a| a.key).collect();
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
        walk.detach(key);
        state.wired.remove(&key);
    }
    state.totals.attached += delta.attached;
    state.totals.removed += delta.removed;
    state.totals.speed_backfilled += delta.speed_backfilled;
    state.totals.writebacks += delta.writebacks;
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
    /// 单位行走链里单位数（增补六 C18；并行挂接）。
    pub walk_units: usize,
    /// 单位行走链里可移动单位数（速度>0）。
    pub walk_movable: usize,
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
    /// 地图域上界现值（`MotionChainCells::map_hi_x/y`；`None`＝未供给完整）。
    pub map_hi: Option<[f32; 2]>,
    /// 地图域下界是否为占位（＝产品缺省 `(0,0)`，未供给）。
    pub map_lo_placeholder: bool,
    /// 位置读穿单位数（增补六 C20：接过行走订单、由行走链 provider 现位作答的
    /// 单位数——这些单位的位置由运动链在管）。
    pub read_through_units: usize,
    /// 仍读放置事实的世界单位数（未接行走订单；读数＝单位记录 `x/y` 逐位）。
    pub placement_fact_units: usize,
    /// 累计挂入／移除／速度回填／钳制后写回。
    pub totals: WireTotals,
}

/// 装配期挂接审计（纯读；车道未装＝世界侧读数 0）。
pub fn audit(
    rt: &UnitCommandRuntime,
    state: &MotionWireState,
    core: Option<&TickExecCore>,
    walk: &UnitWalkRuntime,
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
    let walk_units = walk.attached_count();
    let read_through = walk.engaged_count();
    MotionWireAudit {
        world_units,
        world_movable,
        chain_units,
        chain_movable,
        walk_units,
        walk_movable: walk.movable_count(),
        speed_source: !state.speeds.is_empty(),
        speed_types: state.speeds.len(),
        map_overrides: state.speeds.map_overrides(),
        speed_unresolved,
        foreign_in_chain: chain_units.saturating_sub(state.wired.len()),
        domain_face: rt.domain_face_present(),
        map_lo_placeholder: cells.map_lo_x == 0.0 && cells.map_lo_y == 0.0,
        map_lo: [cells.map_lo_x, cells.map_lo_y],
        map_hi: cells.map_hi_x.zip(cells.map_hi_y).map(|(x, y)| [x, y]),
        read_through_units: read_through,
        placement_fact_units: world_units.saturating_sub(read_through),
        totals: state.totals,
    }
}

/// 审计两行（LF 分隔、无尾换行）：首行单位数——世界里可移动数／运动链里
/// 可移动数／行走链里可移动数三数相等即覆盖完整（增补六 C18 挂接），并报
/// 位置读穿两数（读穿＝接过行走订单的单位数；放置事实＝其余世界单位数，其
/// 读数保持放置事实逐位不变——增补六 C20）；次行地图域矩形——未供给时明示
/// 占位（负坐标目标会被钳到 0）；已供给给出下界与上界四值（上界未供给＝不钳
/// 上界，明示）。
pub fn audit_lines(a: &MotionWireAudit) -> String {
    let speed_source = if a.speed_source {
        format!("umvs({}+{})", a.speed_types, a.map_overrides)
    } else {
        "未供给".to_string()
    };
    let line1 = format!(
        "motion-wire world_units={} world_movable={} chain_units={} chain_movable={} \
         walk_units={} walk_movable={} speed_source={} speed_unresolved={} \
         foreign_in_chain={} domain_face={} attached={} removed={} speed_backfilled={} \
         writebacks={} read_through={} placement_facts={}",
        a.world_units,
        a.world_movable,
        a.chain_units,
        a.chain_movable,
        a.walk_units,
        a.walk_movable,
        speed_source,
        a.speed_unresolved,
        a.foreign_in_chain,
        if a.domain_face { "在场" } else { "缺席" },
        a.totals.attached,
        a.totals.removed,
        a.totals.speed_backfilled,
        a.totals.writebacks,
        a.read_through_units,
        a.placement_fact_units,
    );
    let line2 = if a.map_lo_placeholder {
        "motion-wire map_lo=(0,0) 占位：地图域下界 [Agile+0x6c/0x70] 未供给（产品缺省 0）\
         ——负坐标目标被钳到 0，不是引擎值（E-0250 消费注记五）"
            .to_string()
    } else {
        match a.map_hi {
            Some(hi) => format!(
                "motion-wire map_lo=({},{}) 已供给 map_hi=({},{})（地图域矩形＝地形点表首/末记录\
                 角坐标 T(n)=128·(n−256)；钳制域 [下界, 上界−余量 32]；E-0250 增补五 C11）",
                a.map_lo[0], a.map_lo[1], hi[0], hi[1]
            ),
            None => format!(
                "motion-wire map_lo=({},{}) 已供给（宿主显式给值；上界未供给＝不钳上界）",
                a.map_lo[0], a.map_lo[1]
            ),
        }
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
            walk_units: 59,
            walk_movable: 38,
            speed_source: true,
            speed_types: 1323,
            map_overrides: 0,
            speed_unresolved: 0,
            foreign_in_chain: 0,
            domain_face: false,
            map_lo: [0.0, 0.0],
            map_hi: None,
            map_lo_placeholder: true,
            read_through_units: 0,
            placement_fact_units: 59,
            totals: WireTotals {
                attached: 59,
                removed: 0,
                speed_backfilled: 0,
                writebacks: 2,
            },
        };
        let text = audit_lines(&a);
        let mut lines = text.lines();
        let l1 = lines.next().unwrap();
        assert!(l1.contains("world_units=59 world_movable=38 chain_units=59 chain_movable=38"));
        assert!(l1.contains("speed_source=umvs(1323+0)"));
        assert!(l1.contains("domain_face=缺席"));
        // 增补六 C18／C20／C22：行走链三数与读穿两数（未接单＝全读放置事实）、
        // 钳制后写回数。
        assert!(
            l1.contains("chain_movable=38 walk_units=59 walk_movable=38"),
            "{l1}"
        );
        assert!(
            l1.contains("writebacks=2 read_through=0 placement_facts=59"),
            "{l1}"
        );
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
            walk_units: 0,
            walk_movable: 0,
            speed_source: false,
            speed_types: 0,
            map_overrides: 0,
            speed_unresolved: 0,
            foreign_in_chain: 0,
            domain_face: false,
            map_lo: [-12544.0, -6400.0],
            map_hi: None,
            map_lo_placeholder: false,
            read_through_units: 0,
            placement_fact_units: 0,
            totals: WireTotals::default(),
        };
        a.map_lo_placeholder = false;
        let text = audit_lines(&a);
        let l2 = text.lines().nth(1).unwrap();
        assert!(l2.contains("map_lo=(-12544,-6400) 已供给"), "{l2}");
        assert!(l2.contains("上界未供给"), "{l2}");
        assert!(!l2.contains("占位"), "{l2}");
        // 上界在场：四个值都在行上（增补五 C11）。
        a.map_hi = Some([12032.0, 5888.0]);
        let text = audit_lines(&a);
        let l2 = text.lines().nth(1).unwrap();
        assert!(l2.contains("map_lo=(-12544,-6400) 已供给"), "{l2}");
        assert!(l2.contains("map_hi=(12032,5888)"), "{l2}");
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
        let a = audit(&rt, &state, None, &UnitWalkRuntime::new());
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
        let a = audit(
            &rt,
            &MotionWireState::default(),
            None,
            &UnitWalkRuntime::new(),
        );
        assert!(!a.map_lo_placeholder);
        assert_eq!(a.map_lo[0], -12544.0);
    }
}
