//! E-0319 H6 `CGameCache`：双层字符串 key、名字注册、缺省与 null 门；`SyncStored*` 发包队列；
//! 存档交界事件（2026-12-02 G2-W 纯消费写码窗）。
//!
//! 证据锚（`evidence/summaries/e0319-cache-hashtable-{static,emu}.txt`；发包边界引 E-0210）：
//! - `InitGameCache 0x6f1e73c0`：`6f0516f0` 取 C 串 → 空串（`cmp byte [edi],0`）直接返 0 →
//!   `6f1c3170` 取缓存上下文（对象 `+0x400` 惰性建）→ `6f12070c(0x7fffffff, name, 0x6f9670ec)`
//!   分配 → `6f219980(ctx, name)` 名字注册（同名复用同一表项）。
//! - `Store<T>` 五型统一链 `0x6f1f8220..0x6f1f8380`：`6f1cf890`（gamecache 句柄解析，null→0）→
//!   `6f1c3170`（上下文）→ missionKey 走 `6f050d00`（`jmp 6f0516f0`，RCString→C 串）→ key 走
//!   `6f0516f0` → 类型写核 `6f22c160`(Bool)／`6f22c680`(Int)／`6f22c970`(Real)／`6f22cc60`(Str)／
//!   `6f22cf30`(Unit)；**`StoreUnit` 额外先过类型门 `0x6f1d1550`**。
//! - 读/判/刷同链（`GetStored*`／`HaveStored*`／`FlushStored*` 均 `6f1cf890→6f1c3170→` 双串键）：
//!   Flush 落地 `6f211b50/6f211d70/6f211ed0/6f212000/6f212120`（Bool/Int/Real/Str/Unit）、
//!   `FlushStoredMission 6f211ea0`、`FlushGameCache 6f211a80`。
//! - D 节真字节：`StoreInteger(gc,"mission1","key1",42)` 落 `6f22c680`，栈 4 参
//!   `(0, mission*, key*, 42)`；null 句柄 → 落地写核 0 次。
//! - `SyncStored*` 五型（`0x6f1f88e0..0x6f1f8a60`，31 条/81B）：本地写核
//!   `Boolean 6f22d2f0／Integer 6f22d380／Real 6f22d410／String 6f22d4a0／Unit 6f22d530` ＋
//!   `6f30e9a0`；入口 call 表无 `0x6f1d1550` ⇒ 不过单位门。发包链归 E-0210
//!   （native→`FUN_6f22d4d0`→`FUN_6f252d50`〔Ordinal_501 三串拷贝 0x100 截断〕→`FUN_6f24edb0`，
//!   子码 `0xa006b..0xa006f`；收侧 `SyncStoreString 0xa006f` 零消费）——本模块只记队列条目，
//!   不展开 wire 编码与收侧。
//! - `SaveGameCache 0x6f1f3790`（8 条壳：resolve→ctx→尾跳写档）／`ReloadGameCachesFromDisk
//!   0x6f1f2c40 → 6f1da950`：写档/读档体未取证（E-0319 未决⑤；存档格式归 E-0080/E-0092），
//!   仅留交界事件记录。
//!
//! 分表口径：五型写核与 `FlushStored*` 五核互异，现已由 E-0319 增补（Q8B-EV5，R189）G4
//! 体级补闭未决⑧——`MissionDataReg`（`0xf8`B，ctor `FUN_6f201e80`）内嵌五张独立
//! `TSHashTable<GameCache<T>Reg, HASHKEY_STRIPACKED>` 子表（Int/Real/Bool/Unit/String，
//! 详见 [`super::campaign_store`]），按每型独立值表实现与原版布局完全一致。

use std::collections::BTreeMap;

use super::handle_store::HandleLiveness;

/// `key → V`。
pub type KeyTable<V> = BTreeMap<String, V>;
/// `missionKey → key → V`。
pub type MissionTable<V> = BTreeMap<String, KeyTable<V>>;

/// GameCache 五型存量种类。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum StoredKind {
    Boolean,
    Integer,
    Real,
    Str,
    Unit,
}

impl StoredKind {
    /// 全部五型。
    pub const ALL: [Self; 5] = [
        Self::Boolean,
        Self::Integer,
        Self::Real,
        Self::Str,
        Self::Unit,
    ];

    /// `Store*` 链类型写核 VA。
    pub const fn write_core_va(self) -> u32 {
        match self {
            Self::Boolean => 0x6f22_c160,
            Self::Integer => 0x6f22_c680,
            Self::Real => 0x6f22_c970,
            Self::Str => 0x6f22_cc60,
            Self::Unit => 0x6f22_cf30,
        }
    }

    /// `FlushStored*` 落地核 VA。
    pub const fn flush_core_va(self) -> u32 {
        match self {
            Self::Boolean => 0x6f21_1b50,
            Self::Integer => 0x6f21_1d70,
            Self::Real => 0x6f21_1ed0,
            Self::Str => 0x6f21_2000,
            Self::Unit => 0x6f21_2120,
        }
    }
}

/// `FlushStoredMission 0x6f211ea0`。
pub const FLUSH_STORED_MISSION_CORE_VA: u32 = 0x6f21_1ea0;
/// `FlushGameCache 0x6f211a80`。
pub const FLUSH_GAME_CACHE_CORE_VA: u32 = 0x6f21_1a80;

/// 存量值（五型写入口的统一形）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StoredValue<'a> {
    Boolean(bool),
    Integer(i32),
    Real(f32),
    Str(&'a str),
    Unit(i32),
}

/// `SyncStored*` 五型与 E-0210 子码（`0xa006b..0xa006f SyncStore{Integer,Real,Boolean,Unit,String}`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SyncStoreKind {
    Integer,
    Real,
    Boolean,
    Unit,
    Str,
}

impl SyncStoreKind {
    /// 全部五型（子码升序）。
    pub const ALL: [Self; 5] = [
        Self::Integer,
        Self::Real,
        Self::Boolean,
        Self::Unit,
        Self::Str,
    ];

    /// E-0210 `SyncStore*` 子码（`SyncStoreString 0xa006f` 收侧零消费）。
    pub const fn subcode(self) -> u32 {
        match self {
            Self::Integer => 0xa006b,
            Self::Real => 0xa006c,
            Self::Boolean => 0xa006d,
            Self::Unit => 0xa006e,
            Self::Str => 0xa006f,
        }
    }

    /// E-0210 `SyncClear*` 子码（与 `SyncStore*` 成对，见 E-0210 事实③）。
    pub const fn clear_subcode(self) -> u32 {
        match self {
            Self::Integer => 0xa0070,
            Self::Real => 0xa0071,
            Self::Boolean => 0xa0072,
            Self::Unit => 0xa0073,
            Self::Str => 0xa0074,
        }
    }

    /// native 入口直接调用的本地写核 VA。
    pub const fn local_write_core_va(self) -> u32 {
        match self {
            Self::Boolean => 0x6f22_d2f0,
            Self::Integer => 0x6f22_d380,
            Self::Real => 0x6f22_d410,
            Self::Str => 0x6f22_d4a0,
            Self::Unit => 0x6f22_d530,
        }
    }
}

/// 同步载荷（E-0210：`SyncStore 族=[1 项 dword/float]`；wire 编码不展开）。
#[derive(Debug, Clone, PartialEq)]
pub enum SyncPayload {
    Boolean(bool),
    Integer(i32),
    Real(f32),
    Str(String),
    Unit(i32),
}

/// E-0210 发包队列条目（模型层记录；发送与收侧不在本期范围）。
#[derive(Debug, Clone, PartialEq)]
pub struct SyncStoreRecord {
    /// 条目序（全局单调，自 0 起）。
    pub seq: usize,
    pub kind: SyncStoreKind,
    /// `had_stored == true` 时取 `SyncStore*` 子码 `0xa006b..0xa006f`，否则取 `SyncClear*` 子码
    /// `0xa0070..0xa0074`（E-0210 事实③ Store/Clear 对）。
    pub subcode: u32,
    /// 所属 gamecache 的注册名。
    pub cache_name: String,
    pub mission_key: String,
    pub key: String,
    /// 本地 `GameCache` 在 `(mission_key, key)` 是否已有存量（false 时走 Clear 对，不污染本地表）。
    pub had_stored: bool,
    pub payload: SyncPayload,
}

/// 存档交界事件（`SaveGameCache`／`ReloadGameCachesFromDisk` 过解析/过共享门时的调用
/// 记录；早退面＝解析 null／门不过返 `false` 零记录——E-0319 增补 JGAP-EV Q8 全体；
/// 写档核/重载核深体沿留）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CacheBoundaryEvent {
    /// `SaveGameCache@0x6f1f3790` 被调（缓存名）。
    SaveGameCache { cache_name: String },
    /// `ReloadGameCachesFromDisk@0x6f1f2c40` 被调。
    ReloadGameCachesFromDisk,
}

fn str_lookup<'a, V>(table: &'a MissionTable<V>, mission_key: &str, key: &str) -> Option<&'a V> {
    table.get(mission_key)?.get(key)
}

fn str_write<V>(table: &mut MissionTable<V>, mission_key: &str, key: &str, value: V) -> bool {
    table
        .entry(mission_key.to_string())
        .or_default()
        .insert(key.to_string(), value);
    true
}

fn str_erase<V>(table: &mut MissionTable<V>, mission_key: &str, key: &str) -> bool {
    let removed = table
        .get_mut(mission_key)
        .and_then(|keys| keys.remove(key))
        .is_some();
    if table.get(mission_key).is_some_and(BTreeMap::is_empty) {
        table.remove(mission_key);
    }
    removed
}

fn str_erase_mission<V>(table: &mut MissionTable<V>, mission_key: &str) {
    table.remove(mission_key);
}

fn table_len<V>(table: &MissionTable<V>) -> usize {
    table.values().map(BTreeMap::len).sum()
}

/// 一张 `CGameCache`：五型独立值表，键空间 `(missionKey, key)` 双串。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GameCache {
    /// 名字注册键（`InitGameCache` 同名复用同一表项）。
    pub name: String,
    pub booleans: MissionTable<bool>,
    pub integers: MissionTable<i32>,
    /// f32 位型。
    pub reals: MissionTable<u32>,
    pub strings: MissionTable<String>,
    /// JASS 单位句柄值原样。
    pub units: MissionTable<i32>,
}

impl GameCache {
    pub fn new(name: &str) -> Self {
        GameCache {
            name: name.to_string(),
            ..GameCache::default()
        }
    }

    /// 类型写核直写（`Store{Boolean,Integer,Real,String}` 与 `SyncStored*` 的本地落库口）。
    /// `Unit` 臂**不过类型门**——`SyncStoredUnit` 入口 call 表无 `0x6f1d1550`；`StoreUnit` 须走
    /// [`Self::store_unit`]。
    pub fn store(
        &mut self,
        kind: StoredKind,
        mission_key: &str,
        key: &str,
        value: StoredValue<'_>,
    ) -> bool {
        match (kind, value) {
            (StoredKind::Boolean, StoredValue::Boolean(v)) => {
                str_write(&mut self.booleans, mission_key, key, v)
            }
            (StoredKind::Integer, StoredValue::Integer(v)) => {
                str_write(&mut self.integers, mission_key, key, v)
            }
            (StoredKind::Real, StoredValue::Real(v)) => {
                str_write(&mut self.reals, mission_key, key, v.to_bits())
            }
            (StoredKind::Str, StoredValue::Str(v)) => {
                str_write(&mut self.strings, mission_key, key, v.to_string())
            }
            (StoredKind::Unit, StoredValue::Unit(v)) => {
                str_write(&mut self.units, mission_key, key, v)
            }
            // 型不配对＝调用方缺陷：不落任何表。
            _ => false,
        }
    }

    /// `StoreUnit 0x6f1f8380`：**额外先过类型门 `0x6f1d1550`**——null／不存活单位 → 静默不写。
    pub fn store_unit(
        &mut self,
        alive: &dyn HandleLiveness,
        mission_key: &str,
        key: &str,
        unit: i32,
    ) -> bool {
        if !alive.handle_alive(unit) {
            return false;
        }
        self.store(StoredKind::Unit, mission_key, key, StoredValue::Unit(unit))
    }

    /// 五型读（非命中 → `None`；缺省值由桥按型补）。JASS 读回面 `GetStored*` 仅四标量——1.27
    /// `common.j`／native 表无 `GetStoredUnit`（单位读回＝`RestoreUnit`，E-0319 勘正 K-4 归
    /// E-0318）；`Unit` 臂供 [`Self::have`]（`HaveStoredUnit`）的存在性判定与宿主对账。
    pub fn get(&self, kind: StoredKind, mission_key: &str, key: &str) -> Option<StoredValue<'_>> {
        match kind {
            StoredKind::Boolean => {
                str_lookup(&self.booleans, mission_key, key).map(|b| StoredValue::Boolean(*b))
            }
            StoredKind::Integer => {
                str_lookup(&self.integers, mission_key, key).map(|v| StoredValue::Integer(*v))
            }
            StoredKind::Real => str_lookup(&self.reals, mission_key, key)
                .map(|b| StoredValue::Real(f32::from_bits(*b))),
            StoredKind::Str => {
                str_lookup(&self.strings, mission_key, key).map(|s| StoredValue::Str(s.as_str()))
            }
            StoredKind::Unit => {
                str_lookup(&self.units, mission_key, key).map(|u| StoredValue::Unit(*u))
            }
        }
    }

    /// `HaveStored*`（该型分表在 `(mission,key)` 是否有存量）。
    pub fn have(&self, kind: StoredKind, mission_key: &str, key: &str) -> bool {
        self.get(kind, mission_key, key).is_some()
    }

    /// `FlushStored{Boolean,Integer,Real,String,Unit}`：只删本型分表的槽。
    pub fn flush_stored(&mut self, kind: StoredKind, mission_key: &str, key: &str) -> bool {
        match kind {
            StoredKind::Boolean => str_erase(&mut self.booleans, mission_key, key),
            StoredKind::Integer => str_erase(&mut self.integers, mission_key, key),
            StoredKind::Real => str_erase(&mut self.reals, mission_key, key),
            StoredKind::Str => str_erase(&mut self.strings, mission_key, key),
            StoredKind::Unit => str_erase(&mut self.units, mission_key, key),
        }
    }

    /// `FlushStoredMission(gc, missionKey)`：清该 missionKey 下全部 key（五型同清）。
    pub fn flush_mission(&mut self, mission_key: &str) {
        str_erase_mission(&mut self.booleans, mission_key);
        str_erase_mission(&mut self.integers, mission_key);
        str_erase_mission(&mut self.reals, mission_key);
        str_erase_mission(&mut self.strings, mission_key);
        str_erase_mission(&mut self.units, mission_key);
    }

    /// `FlushGameCache(gc)`：清整张缓存（五型全清；名字注册保留）。
    pub fn flush_all(&mut self) {
        self.booleans.clear();
        self.integers.clear();
        self.reals.clear();
        self.strings.clear();
        self.units.clear();
    }

    /// 五型存量总数（审计/对账面）。
    pub fn len(&self) -> usize {
        table_len(&self.booleans)
            + table_len(&self.integers)
            + table_len(&self.reals)
            + table_len(&self.strings)
            + table_len(&self.units)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    /// D 节：`StoreInteger(gc,"mission1","key1",42)` 落 int 写核；五型同键各落其表。
    #[test]
    fn d_section_two_string_keys_and_five_tables() {
        let mut gc = GameCache::new("cache");
        assert!(gc.store(
            StoredKind::Integer,
            "mission1",
            "key1",
            StoredValue::Integer(42)
        ));
        assert_eq!(
            gc.get(StoredKind::Integer, "mission1", "key1"),
            Some(StoredValue::Integer(42))
        );
        assert!(gc.store(
            StoredKind::Boolean,
            "mission1",
            "key1",
            StoredValue::Boolean(true)
        ));
        assert!(gc.store(StoredKind::Real, "mission1", "key1", StoredValue::Real(2.5)));
        assert!(gc.store(StoredKind::Str, "mission1", "key1", StoredValue::Str("s")));
        for kind in [StoredKind::Boolean, StoredKind::Real, StoredKind::Str] {
            assert!(gc.have(kind, "mission1", "key1"));
        }
        assert!(!gc.have(StoredKind::Unit, "mission1", "key1"));
        assert_eq!(
            gc.get(StoredKind::Integer, "mission2", "key1"),
            None,
            "missionKey 与 key 双层定位"
        );
        assert_eq!(gc.get(StoredKind::Integer, "mission1", "key2"), None);
        assert_eq!(gc.len(), 4);
    }

    /// `StoreUnit` 过类型门：null／不存活 → 不写；存活 → 落槽，`GetStoredUnit` 返原值。
    #[test]
    fn store_unit_passes_type_gate() {
        let mut gc = GameCache::new("cache");
        let live = BTreeSet::from([0x8000_0001u32 as i32, 0x8000_0002u32 as i32]);
        let dead = BTreeSet::from([0x8000_0002u32 as i32]);
        assert!(!gc.store_unit(&dead, "m", "k", 0x8000_0001u32 as i32));
        assert!(!gc.have(StoredKind::Unit, "m", "k"));
        assert!(!gc.store_unit(&live, "m", "k", 0));
        assert!(gc.store_unit(&live, "m", "k", 0x8000_0001u32 as i32));
        assert_eq!(
            gc.get(StoredKind::Unit, "m", "k"),
            Some(StoredValue::Unit(0x8000_0001u32 as i32))
        );
    }

    /// `SyncStoredUnit` 本地落库口不过类型门（入口 call 表无 `0x6f1d1550`）。
    #[test]
    fn store_unit_direct_write_skips_gate() {
        let mut gc = GameCache::new("cache");
        assert!(gc.store(StoredKind::Unit, "m", "k", StoredValue::Unit(0)));
        assert!(gc.store(
            StoredKind::Unit,
            "m",
            "j",
            StoredValue::Unit(0x8000_0001u32 as i32)
        ));
        assert_eq!(
            gc.get(StoredKind::Unit, "m", "k"),
            Some(StoredValue::Unit(0))
        );
        // 型不配对不落表。
        assert!(!gc.store(StoredKind::Unit, "m", "i", StoredValue::Integer(1)));
        assert!(!gc.have(StoredKind::Unit, "m", "i"));
    }

    #[test]
    fn flush_scopes() {
        let mut gc = GameCache::new("cache");
        for kind in StoredKind::ALL {
            let v = match kind {
                StoredKind::Boolean => StoredValue::Boolean(true),
                StoredKind::Integer => StoredValue::Integer(1),
                StoredKind::Real => StoredValue::Real(1.0),
                StoredKind::Str => StoredValue::Str("x"),
                StoredKind::Unit => StoredValue::Unit(5),
            };
            if kind == StoredKind::Unit {
                let live = BTreeSet::from([5, 6]);
                assert!(gc.store_unit(&live, "m1", "k1", 5));
                assert!(gc.store_unit(&live, "m2", "k1", 6));
                assert!(gc.store_unit(&live, "m1", "k2", 5));
            } else {
                assert!(gc.store(kind, "m1", "k1", v));
                assert!(gc.store(kind, "m2", "k1", v));
                assert!(gc.store(kind, "m1", "k2", v));
            }
        }
        // FlushStoredInteger 只删 int 的 (m1,k1)。
        assert!(gc.flush_stored(StoredKind::Integer, "m1", "k1"));
        assert!(!gc.have(StoredKind::Integer, "m1", "k1"));
        assert!(gc.have(StoredKind::Real, "m1", "k1"));
        // FlushGameCache 五型全清、名字保留。
        gc.flush_all();
        assert!(gc.is_empty());
        assert_eq!(gc.name, "cache");
        // FlushStoredMission 清该 mission 下全部 key。
        let live = BTreeSet::from([5]);
        assert!(gc.store(StoredKind::Integer, "m1", "k1", StoredValue::Integer(7)));
        assert!(gc.store(StoredKind::Str, "m1", "k2", StoredValue::Str("z")));
        assert!(gc.store_unit(&live, "m1", "k3", 5));
        assert!(gc.store(StoredKind::Integer, "m2", "k1", StoredValue::Integer(8)));
        gc.flush_mission("m1");
        assert_eq!(gc.get(StoredKind::Integer, "m1", "k1"), None);
        assert_eq!(gc.get(StoredKind::Str, "m1", "k2"), None);
        assert_eq!(gc.get(StoredKind::Unit, "m1", "k3"), None);
        assert_eq!(
            gc.get(StoredKind::Integer, "m2", "k1"),
            Some(StoredValue::Integer(8))
        );
    }

    /// E-0210 子码与本地写核对表。
    #[test]
    fn sync_kind_subcodes_and_cores() {
        let subcodes: Vec<u32> = SyncStoreKind::ALL.iter().map(|k| k.subcode()).collect();
        assert_eq!(subcodes, [0xa006b, 0xa006c, 0xa006d, 0xa006e, 0xa006f]);
        assert_eq!(
            SyncStoreKind::Str.subcode(),
            0xa006f,
            "SyncStoreString 0xa006f"
        );
        assert_eq!(SyncStoreKind::Integer.local_write_core_va(), 0x6f22_d380);
        assert_eq!(SyncStoreKind::Boolean.local_write_core_va(), 0x6f22_d2f0);
        assert_eq!(SyncStoreKind::Real.local_write_core_va(), 0x6f22_d410);
        assert_eq!(SyncStoreKind::Str.local_write_core_va(), 0x6f22_d4a0);
        assert_eq!(SyncStoreKind::Unit.local_write_core_va(), 0x6f22_d530);
    }

    #[test]
    fn stored_kind_cores_match_summary() {
        assert_eq!(StoredKind::Boolean.write_core_va(), 0x6f22_c160);
        assert_eq!(StoredKind::Integer.write_core_va(), 0x6f22_c680);
        assert_eq!(StoredKind::Real.write_core_va(), 0x6f22_c970);
        assert_eq!(StoredKind::Str.write_core_va(), 0x6f22_cc60);
        assert_eq!(StoredKind::Unit.write_core_va(), 0x6f22_cf30);
        assert_eq!(StoredKind::Boolean.flush_core_va(), 0x6f21_1b50);
        assert_eq!(StoredKind::Integer.flush_core_va(), 0x6f21_1d70);
        assert_eq!(StoredKind::Real.flush_core_va(), 0x6f21_1ed0);
        assert_eq!(StoredKind::Str.flush_core_va(), 0x6f21_2000);
        assert_eq!(StoredKind::Unit.flush_core_va(), 0x6f21_2120);
    }
}
