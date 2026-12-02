//! E-0319 H2/H3 `CHashtable`：双层 key 与标量四型分表（2026-12-02 G2-W 纯消费写码窗）。
//!
//! 证据锚（`evidence/summaries/e0319-cache-hashtable-{static,emu}.txt`）：
//! - `InitHashtable 0x6f1e74d0`：`6f1c31a0`（上下文，对象 `+0x404` 惰性建）＋`6f2151e0`（桶表构造）
//!   → 返回句柄；对象取其 `+0x24` 存储槽 id（各 Save/Load 核 `push [esi+0x24]`）。
//! - 句柄解析 `6f1cf9d0`：`test esi,esi; je → xor eax,eax`（null 句柄 → 0，整链静默）。
//! - 桶查找 `6f215230(this, key, 1)`：`test esi,esi; jne; … xor eax,eax; ret 8`（key 为 0 返 0 早退）
//!   ——契约 H2「键为 0 时桶查找立即失败」的机制锚（层次归属另见证据档勘正候选 K-5）。
//! - 标量四型写核 `Bool 6f22c190→6f22c2b0`／`Int 6f22c6b0→6f22c7c0→6f22c710`／`Real 6f22c9a0→
//!   6f22cab0`／`Str 6f22cc90→6f22cd80`：骨架同构而终核互异——C 节真字节同 `(parent,child)` 四型
//!   分别命中各自终核（`got=4 exp=4`）⇒ **分表不共享槽**，同键四型互不覆盖、互不可见。
//! - 删核 `RemoveSaved{Boolean,Handle,Integer,Real,String}` → `6f211b80／6f211ca0／6f211da0／
//!   6f211f00／6f212030`；`FlushChildHashtable → 6f211a60`；`FlushParentHashtable → 6f211a90`
//!   （两核体未入档：清域口径取 `common.j` 声明注释——前者清该 parentKey 下全部子键，后者清
//!   所有 parentKey 下该 childKey）。
//!
//! 缺省：`Load{Boolean,Integer,Real,Str}` 非命中返 `false／0／0.0／""`。

use std::collections::BTreeMap;

use super::handle_store::{HandleLiveness, HandleValueTable, SharedHandleKind};

/// `childKey → V`。
pub type ChildTable<V> = BTreeMap<i32, V>;
/// `parentKey → childKey → V`。
pub type ParentTable<V> = BTreeMap<i32, ChildTable<V>>;

/// 标量四型（H3 分表）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ScalarKind {
    Boolean,
    Integer,
    Real,
    Str,
}

impl ScalarKind {
    /// 全部四型。
    pub const ALL: [Self; 4] = [Self::Boolean, Self::Integer, Self::Real, Self::Str];

    /// 该型的终核 VA（C 节真字节序列 `[bool 0x6f22c2b0, int 0x6f22c7c0, real 0x6f22cab0,
    /// str 0x6f22cd80]`——四型互异＝分表定谳）。
    pub const fn final_writer_va(self) -> u32 {
        match self {
            Self::Boolean => 0x6f22_c2b0,
            Self::Integer => 0x6f22_c7c0,
            Self::Real => 0x6f22_cab0,
            Self::Str => 0x6f22_cd80,
        }
    }

    /// 入口 native 所调写核（静态摘要 §2：`SaveBoolean→6f22c190`、`SaveInteger→6f22c6b0`、
    /// `SaveReal→6f22c9a0`、`SaveStr→6f22cc90`）。
    pub const fn write_core_va(self) -> u32 {
        match self {
            Self::Boolean => 0x6f22_c190,
            Self::Integer => 0x6f22_c6b0,
            Self::Real => 0x6f22_c9a0,
            Self::Str => 0x6f22_cc90,
        }
    }

    /// `RemoveSaved*` 核。
    pub const fn remove_core_va(self) -> u32 {
        match self {
            Self::Boolean => 0x6f21_1b80,
            Self::Integer => 0x6f21_1da0,
            Self::Real => 0x6f21_1f00,
            Self::Str => 0x6f21_2030,
        }
    }
}

/// 标量值（分表写入口／读回面的统一形）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ScalarValue<'a> {
    Boolean(bool),
    Integer(i32),
    Real(f32),
    Str(&'a str),
}

fn lookup<'a, V>(table: &'a ParentTable<V>, parent_key: i32, child_key: i32) -> Option<&'a V> {
    if parent_key == 0 {
        return None;
    }
    table.get(&parent_key)?.get(&child_key)
}

fn write<V>(table: &mut ParentTable<V>, parent_key: i32, child_key: i32, value: V) -> bool {
    if parent_key == 0 {
        return false;
    }
    table
        .entry(parent_key)
        .or_default()
        .insert(child_key, value);
    true
}

fn erase<V>(table: &mut ParentTable<V>, parent_key: i32, child_key: i32) -> bool {
    if parent_key == 0 {
        return false;
    }
    let removed = table
        .get_mut(&parent_key)
        .and_then(|child| child.remove(&child_key))
        .is_some();
    if table.get(&parent_key).is_some_and(BTreeMap::is_empty) {
        table.remove(&parent_key);
    }
    removed
}

fn erase_child<V>(table: &mut ParentTable<V>, parent_key: i32) {
    table.remove(&parent_key);
}

fn erase_parent<V>(table: &mut ParentTable<V>, child_key: i32) {
    for child in table.values_mut() {
        child.remove(&child_key);
    }
    table.retain(|_, child| !child.is_empty());
}

/// 一张 `CHashtable`：四张标量分表＋一张句柄统一值表，键空间均为 `(parentKey, childKey)` 两层。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Hashtable {
    /// 对象 `+0x24` 存储槽 id（`InitHashtable` 产物序；各表借此在存储上下文里分桶）。
    pub slot_id: i32,
    /// `Boolean` 分表。
    pub booleans: ParentTable<bool>,
    /// `Integer` 分表。
    pub integers: ParentTable<i32>,
    /// `Real` 分表（f32 位型，NaN 载荷原样保真）。
    pub reals: ParentTable<u32>,
    /// `Str` 分表。
    pub strings: ParentTable<String>,
    /// 句柄族统一值表（H4/H5）。
    pub handles: HandleValueTable,
}

impl Hashtable {
    pub fn new(slot_id: i32) -> Self {
        Hashtable {
            slot_id,
            ..Hashtable::default()
        }
    }

    /// 标量写（各型落各自分表）；`parentKey==0` 桶查找失败 → 不写，返 `false`。
    pub fn save_scalar(
        &mut self,
        kind: ScalarKind,
        parent_key: i32,
        child_key: i32,
        value: ScalarValue<'_>,
    ) -> bool {
        match (kind, value) {
            (ScalarKind::Boolean, ScalarValue::Boolean(v)) => {
                write(&mut self.booleans, parent_key, child_key, v)
            }
            (ScalarKind::Integer, ScalarValue::Integer(v)) => {
                write(&mut self.integers, parent_key, child_key, v)
            }
            (ScalarKind::Real, ScalarValue::Real(v)) => {
                write(&mut self.reals, parent_key, child_key, v.to_bits())
            }
            (ScalarKind::Str, ScalarValue::Str(v)) => {
                write(&mut self.strings, parent_key, child_key, v.to_string())
            }
            // 型不配对＝调用方缺陷：不落任何表。
            _ => false,
        }
    }

    /// 标量读（非命中 → `None`；缺省值由桥按型补）。
    pub fn load_scalar(
        &self,
        kind: ScalarKind,
        parent_key: i32,
        child_key: i32,
    ) -> Option<ScalarValue<'_>> {
        match kind {
            ScalarKind::Boolean => {
                lookup(&self.booleans, parent_key, child_key).map(|b| ScalarValue::Boolean(*b))
            }
            ScalarKind::Integer => {
                lookup(&self.integers, parent_key, child_key).map(|v| ScalarValue::Integer(*v))
            }
            ScalarKind::Real => lookup(&self.reals, parent_key, child_key)
                .map(|b| ScalarValue::Real(f32::from_bits(*b))),
            ScalarKind::Str => {
                lookup(&self.strings, parent_key, child_key).map(|s| ScalarValue::Str(s.as_str()))
            }
        }
    }

    /// 该型分表在 `(parent,child)` 是否有存量（`HaveSaved*` 的存在性面）。
    pub fn have_scalar(&self, kind: ScalarKind, parent_key: i32, child_key: i32) -> bool {
        match kind {
            ScalarKind::Boolean => lookup(&self.booleans, parent_key, child_key).is_some(),
            ScalarKind::Integer => lookup(&self.integers, parent_key, child_key).is_some(),
            ScalarKind::Real => lookup(&self.reals, parent_key, child_key).is_some(),
            ScalarKind::Str => lookup(&self.strings, parent_key, child_key).is_some(),
        }
    }

    /// `RemoveSaved{Boolean,Integer,Real,String}`：只删本型分表的槽（其余三型与句柄表不动）。
    pub fn remove_scalar(&mut self, kind: ScalarKind, parent_key: i32, child_key: i32) -> bool {
        match kind {
            ScalarKind::Boolean => erase(&mut self.booleans, parent_key, child_key),
            ScalarKind::Integer => erase(&mut self.integers, parent_key, child_key),
            ScalarKind::Real => erase(&mut self.reals, parent_key, child_key),
            ScalarKind::Str => erase(&mut self.strings, parent_key, child_key),
        }
    }

    /// `RemoveSavedHandle`（核 `6f211ca0`）：删句柄值表槽（不分 tag）。
    pub fn remove_handle(&mut self, parent_key: i32, child_key: i32) -> bool {
        self.handles.remove(parent_key, child_key)
    }

    /// `HaveSavedHandle` 的存在性面（H3 契约：按分表——此处为句柄值表）。
    pub fn have_handle(&self, parent_key: i32, child_key: i32) -> bool {
        self.handles.get(parent_key, child_key).is_some()
    }

    /// `FlushChildHashtable(ht, parentKey)`：清该 parentKey 下全部子键（四标量分表＋句柄值表）。
    pub fn flush_child(&mut self, parent_key: i32) {
        erase_child(&mut self.booleans, parent_key);
        erase_child(&mut self.integers, parent_key);
        erase_child(&mut self.reals, parent_key);
        erase_child(&mut self.strings, parent_key);
        self.handles.flush_child(parent_key);
    }

    /// `FlushParentHashtable(ht, childKey)`：清所有 parentKey 下的该 childKey（五表同清）。
    pub fn flush_parent(&mut self, child_key: i32) {
        erase_parent(&mut self.booleans, child_key);
        erase_parent(&mut self.integers, child_key);
        erase_parent(&mut self.reals, child_key);
        erase_parent(&mut self.strings, child_key);
        self.handles.flush_parent(child_key);
    }

    /// 67 独立核心 `Save*Handle`（委托句柄值表；门序见 [`HandleValueTable::save_independent`]）。
    pub fn save_handle(
        &mut self,
        alive: &dyn HandleLiveness,
        parent_key: i32,
        child_key: i32,
        handle: i32,
    ) -> bool {
        self.handles
            .save_independent(alive, parent_key, child_key, handle)
    }

    /// 67 独立核心 `Load*Handle`。
    pub fn load_handle(
        &self,
        alive: &dyn HandleLiveness,
        parent_key: i32,
        child_key: i32,
    ) -> Option<i32> {
        self.handles.load_independent(alive, parent_key, child_key)
    }

    /// 5 共享核心 `Save*Handle`（无门直写，携 tag）。
    pub fn save_shared_handle(
        &mut self,
        parent_key: i32,
        child_key: i32,
        kind: SharedHandleKind,
        handle: i32,
    ) -> bool {
        self.handles
            .save_shared(parent_key, child_key, kind, handle)
    }

    /// 5 共享核心 `Load*Handle`（tag 门）。
    pub fn load_shared_handle(
        &self,
        parent_key: i32,
        child_key: i32,
        kind: SharedHandleKind,
    ) -> Option<i32> {
        self.handles.load_shared(parent_key, child_key, kind)
    }

    /// 标量存量总数（四分表之和；审计/对账面）。
    pub fn scalar_len(&self) -> usize {
        table_len(&self.booleans)
            + table_len(&self.integers)
            + table_len(&self.reals)
            + table_len(&self.strings)
    }
}

fn table_len<V>(table: &ParentTable<V>) -> usize {
    table.values().map(BTreeMap::len).sum()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    /// real 读回的位型（测试比较面）。
    fn real_bits(v: Option<ScalarValue<'_>>) -> Option<u32> {
        match v {
            Some(ScalarValue::Real(f)) => Some(f.to_bits()),
            _ => None,
        }
    }

    /// C 节：同 `(parent,child)` 四标量各落其表（终核互异）——同键互不覆盖、互不可见。
    #[test]
    fn c_section_four_scalar_tables_same_key() {
        // 探针实参：`(slotid=0xAAA, parent=0xBBB, child=0xBBB)`。
        let (parent, child) = (0xBBB, 0xBBB);
        let mut ht = Hashtable::new(0xAAA);
        let seq: [(ScalarKind, ScalarValue<'_>); 4] = [
            (ScalarKind::Boolean, ScalarValue::Boolean(true)),
            (ScalarKind::Integer, ScalarValue::Integer(0x1234)),
            (ScalarKind::Real, ScalarValue::Real(1.5)),
            (ScalarKind::Str, ScalarValue::Str("s")),
        ];
        let mut finals = Vec::new();
        for (kind, value) in seq {
            assert!(ht.save_scalar(kind, parent, child, value));
            finals.push(kind.final_writer_va());
        }
        assert_eq!(finals, [0x6f22_c2b0, 0x6f22_c7c0, 0x6f22_cab0, 0x6f22_cd80]);
        assert_eq!(
            ht.load_scalar(ScalarKind::Boolean, parent, child),
            Some(ScalarValue::Boolean(true))
        );
        assert_eq!(
            ht.load_scalar(ScalarKind::Integer, parent, child),
            Some(ScalarValue::Integer(0x1234))
        );
        assert_eq!(
            ht.load_scalar(ScalarKind::Real, parent, child),
            Some(ScalarValue::Real(1.5))
        );
        assert_eq!(
            ht.load_scalar(ScalarKind::Str, parent, child),
            Some(ScalarValue::Str("s"))
        );
        for kind in ScalarKind::ALL {
            assert!(ht.have_scalar(kind, parent, child));
        }
    }

    #[test]
    fn same_type_overwrites_and_defaults_miss() {
        let mut ht = Hashtable::new(1);
        assert!(ht.save_scalar(ScalarKind::Integer, 1, 1, ScalarValue::Integer(5)));
        assert!(ht.save_scalar(ScalarKind::Integer, 1, 1, ScalarValue::Integer(9)));
        assert_eq!(
            ht.load_scalar(ScalarKind::Integer, 1, 1),
            Some(ScalarValue::Integer(9))
        );
        assert_eq!(ht.load_scalar(ScalarKind::Real, 1, 1), None);
        assert_eq!(ht.load_scalar(ScalarKind::Boolean, 1, 1), None);
        assert_eq!(ht.load_scalar(ScalarKind::Str, 1, 1), None);
        assert!(!ht.have_scalar(ScalarKind::Real, 1, 1));
        // 型不配对不落表。
        assert!(!ht.save_scalar(ScalarKind::Real, 1, 2, ScalarValue::Integer(3)));
        assert_eq!(ht.scalar_len(), 1);
    }

    /// H2：`parentKey==0` 桶查找失败——四标量写不落槽、读缺省、HaveSaved 假；`childKey` 任意。
    #[test]
    fn parent_key_zero_fails_and_child_key_unbounded() {
        let mut ht = Hashtable::new(1);
        assert!(!ht.save_scalar(ScalarKind::Integer, 0, 7, ScalarValue::Integer(5)));
        assert!(!ht.save_scalar(ScalarKind::Boolean, 0, 0, ScalarValue::Boolean(true)));
        assert!(!ht.have_scalar(ScalarKind::Integer, 0, 7));
        assert!(ht.scalar_len() == 0);
        for child in [0, -1, i32::MIN, i32::MAX] {
            assert!(ht.save_scalar(ScalarKind::Real, 3, child, ScalarValue::Real(-0.0)));
            assert_eq!(
                real_bits(ht.load_scalar(ScalarKind::Real, 3, child)),
                Some((-0.0f32).to_bits())
            );
        }
        // NaN 载荷原样保真。
        let nan = f32::from_bits(0x7fc0_0001);
        assert!(ht.save_scalar(ScalarKind::Real, 3, 99, ScalarValue::Real(nan)));
        assert_eq!(
            real_bits(ht.load_scalar(ScalarKind::Real, 3, 99)),
            Some(0x7fc0_0001)
        );
    }

    #[test]
    fn remove_only_own_table_and_flush_scopes() {
        let live = BTreeSet::from([77]);
        let mut ht = Hashtable::new(1);
        for kind in ScalarKind::ALL {
            let v = match kind {
                ScalarKind::Boolean => ScalarValue::Boolean(false),
                ScalarKind::Integer => ScalarValue::Integer(1),
                ScalarKind::Real => ScalarValue::Real(2.0),
                ScalarKind::Str => ScalarValue::Str("x"),
            };
            assert!(ht.save_scalar(kind, 1, 1, v));
            assert!(ht.save_scalar(kind, 2, 1, v));
            assert!(ht.save_scalar(kind, 1, 2, v));
        }
        assert!(ht.save_handle(&live, 1, 1, 77));
        assert!(ht.save_handle(&live, 2, 1, 77));
        // RemoveSavedInteger 只删 int 表的 (1,1)。
        assert!(ht.remove_scalar(ScalarKind::Integer, 1, 1));
        assert!(!ht.have_scalar(ScalarKind::Integer, 1, 1));
        assert!(ht.have_scalar(ScalarKind::Real, 1, 1));
        assert!(ht.have_handle(1, 1));
        // FlushParentHashtable(ht, 1)：清所有 parent 下的 child 1。
        ht.flush_parent(1);
        for kind in ScalarKind::ALL {
            assert!(!ht.have_scalar(kind, 1, 1));
            assert!(!ht.have_scalar(kind, 2, 1));
            assert!(ht.have_scalar(kind, 1, 2));
        }
        assert!(!ht.have_handle(1, 1));
        assert!(!ht.have_handle(2, 1));
        // FlushChildHashtable(ht, 1)：清 parent 1 下全部子键。
        ht.flush_child(1);
        for kind in ScalarKind::ALL {
            assert!(!ht.have_scalar(kind, 1, 2));
        }
        assert_eq!(ht.scalar_len(), 0);
        assert!(ht.handles.is_empty());
    }

    #[test]
    fn scalar_core_addresses_match_summary() {
        assert_eq!(ScalarKind::Boolean.write_core_va(), 0x6f22_c190);
        assert_eq!(ScalarKind::Integer.write_core_va(), 0x6f22_c6b0);
        assert_eq!(ScalarKind::Real.write_core_va(), 0x6f22_c9a0);
        assert_eq!(ScalarKind::Str.write_core_va(), 0x6f22_cc90);
        assert_eq!(ScalarKind::Boolean.remove_core_va(), 0x6f21_1b80);
        assert_eq!(ScalarKind::Integer.remove_core_va(), 0x6f21_1da0);
        assert_eq!(ScalarKind::Real.remove_core_va(), 0x6f21_1f00);
        assert_eq!(ScalarKind::Str.remove_core_va(), 0x6f21_2030);
    }
}
