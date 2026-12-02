//! E-0319 H4/H5 句柄族统一值表（`CHashtable` 句柄槽；2026-12-02 G2-W 纯消费写码窗）。
//!
//! 证据锚（`evidence/summaries/e0319-cache-hashtable-{static,emu}.txt`，90/90 真字节）：
//! - 77 名 `Save/Load*Handle` 共用**一张**句柄值表：写核 `6f22c470(slotid,[parent],[child],value,tag)`
//!   （`ret 0x14`，5 参，tag 为第 5 参）→ `6f22c570`；读核 `6f2157c0(ctx,slotid,parent,child)`
//!   （`ret 0xc`，3 参）。值表存的是 **JASS 句柄值原样**（Save 核 `push [ebp+0xc]`），Load 返回
//!   亦为存量原值（`and eax,esi`）。
//! - 67 独立核心（Load `0x6f1d1910..0x6f1d2310` 33 份＋Save `0x6f1d2360..0x6f1d2db0` 34 份，步长
//!   `0x50`）写 `tag=1`（`push 1`），读**不校验 tag**；5 共享核心（Load `0x6f1f09c0`／Save
//!   `0x6f1f3a90`）入口以 `mov ecx,<imm>` 传类型 tag，写 `push edi`、读侧 `6f2158d0` 取存量 tag 后
//!   `cmp eax,[ebp-4]`。
//! - 存活门＝按类型校验器阶梯 `0x6f1ce990` 起步长 `0x140`：36 份逐字节同构、比对 4CC 全为
//!   `0x2b61676c`——句柄解析 → 存活位 `[obj+0x20]==0` → 引用计数，**非 RTTI、无跨类型类型门**
//!   （同类型 Save/Load 共用一份；类型正确性只在 JASS 签名层）。
//! - Save 核 `0x6f1d2d10`：类型门（`call 6f1d1550`）返 0 → **静默不写**（B-3 `gate=0 no write`），
//!   门先于写核 `6f22c470` 内的桶查找；5 共享型 Save 核 `0x6f1f3a90` **无门直写**（B-5
//!   `bypasses type gate`）。Load 核：`neg eax; sbb eax,eax; and eax,esi` → 门失败返 null（F2
//!   存活门 0→`0x0`）、存活返存量原值（F2 1→`0xdead00`）。
//! - 共享 Load 核 tag 门：请求 6／存量 3 → `0x0`；6==6 → `0xc0ffee`（F1）。
//!
//! 边界：`parentKey==0` 按契约 H2 落「桶查找失败」（写不落槽、读返缺省）——机制层次归属见
//! `docs/evidence/e0319.md` 勘正候选 K-5（`6f215230` 零键门 asm 直读作用于 slot id）。

use std::collections::BTreeMap;

/// 67 独立核心写入的 tag（Save 核 `push 1`）。
pub const TAG_INDEPENDENT_CORE: i32 = 1;

/// 5 共享核心的类型 tag（入口 `mov ecx,<imm>`；A2 节 77 名薄壳真跑逐名实测）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SharedHandleKind {
    /// `Save/LoadTextTagHandle`。
    TextTag,
    /// `Save/LoadLightningHandle`。
    Lightning,
    /// `Save/LoadImageHandle`。
    Image,
    /// `Save/LoadUbersplatHandle`。
    Ubersplat,
    /// `Save/LoadFogStateHandle`。
    FogState,
}

impl SharedHandleKind {
    /// 全部 5 型（tag 升序）。
    pub const ALL: [Self; 5] = [
        Self::TextTag,
        Self::Lightning,
        Self::Image,
        Self::Ubersplat,
        Self::FogState,
    ];

    /// 类型 tag（A2：FogState=6／Ubersplat=5／Image=4／Lightning=3／TextTag=2）。
    pub const fn tag(self) -> i32 {
        match self {
            Self::TextTag => 2,
            Self::Lightning => 3,
            Self::Image => 4,
            Self::Ubersplat => 5,
            Self::FogState => 6,
        }
    }

    /// tag 反查（`2..=6` 之外返 `None`）。
    pub const fn from_tag(tag: i32) -> Option<Self> {
        match tag {
            2 => Some(Self::TextTag),
            3 => Some(Self::Lightning),
            4 => Some(Self::Image),
            5 => Some(Self::Ubersplat),
            6 => Some(Self::FogState),
            _ => None,
        }
    }
}

/// 类型无关的句柄存活门——校验器阶梯的模型面（36 份同构：句柄能解析到存活对象即过门，
/// 与请求类型无关；`handle == 0` 恒不过门，对应校验器 `test esi,esi; je → xor eax,eax`）。
pub trait HandleLiveness {
    /// 句柄是否解析到存活（未登记销毁）的对象。
    fn handle_alive(&self, handle: i32) -> bool;
}

/// 常值门：宿主先在只读视图上求好门值，再以本门驱动写路径（保持门序单一在
/// [`HandleValueTable::save_independent`]，同时规避「读各句柄域」与「写值表」对同一宿主的
/// 读写借用冲突）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ConstGate(pub bool);

impl HandleLiveness for ConstGate {
    fn handle_alive(&self, handle: i32) -> bool {
        handle != 0 && self.0
    }
}

/// 句柄槽存量：JASS 句柄值原样＋写入时的 tag。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoredHandle {
    pub value: i32,
    pub tag: i32,
}

/// 槽写入审计行 `(parentKey, childKey, value, tag)`。
pub type HandleWrite = (i32, i32, i32, i32);

/// 句柄族统一值表：`parentKey → childKey → (value, tag)`。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HandleValueTable {
    slots: BTreeMap<i32, BTreeMap<i32, StoredHandle>>,
    /// 落槽审计序（每次成功写入一行；对应写核 `6f22c470` 命中）。
    write_log: Vec<HandleWrite>,
}

impl HandleValueTable {
    pub fn new() -> Self {
        Self::default()
    }

    /// 存量读（值＋tag）；`parentKey==0` 或无存量 → `None`。
    pub fn get(&self, parent_key: i32, child_key: i32) -> Option<StoredHandle> {
        if parent_key == 0 {
            return None;
        }
        self.slots
            .get(&parent_key)
            .and_then(|child| child.get(&child_key))
            .copied()
    }

    /// 落槽审计序。
    pub fn write_log(&self) -> &[HandleWrite] {
        &self.write_log
    }

    /// 存量条目数（审计/对账面）。
    pub fn len(&self) -> usize {
        self.slots.values().map(BTreeMap::len).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.slots.values().all(BTreeMap::is_empty)
    }

    /// 删槽（不分 tag）；返回是否确有存量被删。
    pub fn remove(&mut self, parent_key: i32, child_key: i32) -> bool {
        let removed = self
            .slots
            .get_mut(&parent_key)
            .and_then(|child| child.remove(&child_key))
            .is_some();
        if self.slots.get(&parent_key).is_some_and(BTreeMap::is_empty) {
            self.slots.remove(&parent_key);
        }
        removed
    }

    /// 清整个 parentKey 桶（`FlushChildHashtable` 的句柄表部分）。
    pub fn flush_child(&mut self, parent_key: i32) {
        self.slots.remove(&parent_key);
    }

    /// 清所有 parentKey 下该 childKey（`FlushParentHashtable` 的句柄表部分）。
    pub fn flush_parent(&mut self, child_key: i32) {
        for child in self.slots.values_mut() {
            child.remove(&child_key);
        }
        self.slots.retain(|_, child| !child.is_empty());
    }

    /// 67 独立核心写（Save 核 `0x6f1d2d10`）：类型门先判（null／不存活句柄 → **静默不写**），
    /// 再过桶查找（H2：`parentKey==0` 不落槽）；存活 → 落槽 `tag=1`。返回是否落槽。
    pub fn save_independent(
        &mut self,
        alive: &dyn HandleLiveness,
        parent_key: i32,
        child_key: i32,
        handle: i32,
    ) -> bool {
        // 类型门：校验器返 0 → 不写（核体 `call 6f1d1550; test eax,eax; je`）。
        if !alive.handle_alive(handle) {
            return false;
        }
        // 写核 `6f22c470` 内桶查找失败 → 不落槽。
        if parent_key == 0 {
            return false;
        }
        self.put(parent_key, child_key, handle, TAG_INDEPENDENT_CORE);
        true
    }

    /// 67 独立核心读：取存量 → 过同一存活门（`neg/sbb/and`）；失败返 `None`（null），存活返
    /// **存量原值**（不校验 tag）。
    pub fn load_independent(
        &self,
        alive: &dyn HandleLiveness,
        parent_key: i32,
        child_key: i32,
    ) -> Option<i32> {
        let stored = self.get(parent_key, child_key)?;
        (stored.value != 0 && alive.handle_alive(stored.value)).then_some(stored.value)
    }

    /// 5 共享核心写（Save 核 `0x6f1f3a90`）：**无类型门直写**（句柄值原样，含 null），携带类型 tag。
    pub fn save_shared(
        &mut self,
        parent_key: i32,
        child_key: i32,
        kind: SharedHandleKind,
        handle: i32,
    ) -> bool {
        if parent_key == 0 {
            return false;
        }
        self.put(parent_key, child_key, handle, kind.tag());
        true
    }

    /// 5 共享核心读（Load 核 `0x6f1f09c0`）：读存量后 `cmp eax,[ebp-4]`，tag 失配返 `None`（null）；
    /// 命中返存量原值（**不过存活门**——共享核仅 tag 门，见证据档消费注记未决⑦）。
    pub fn load_shared(
        &self,
        parent_key: i32,
        child_key: i32,
        kind: SharedHandleKind,
    ) -> Option<i32> {
        let stored = self.get(parent_key, child_key)?;
        (stored.tag == kind.tag()).then_some(stored.value)
    }

    fn put(&mut self, parent_key: i32, child_key: i32, value: i32, tag: i32) {
        self.slots
            .entry(parent_key)
            .or_default()
            .insert(child_key, StoredHandle { value, tag });
        self.write_log.push((parent_key, child_key, value, tag));
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    /// 集合门：句柄在集合内即存活（对应 emu B/F 节的 `gate["ret"]`／`alive["v"]` 受控桩）。
    impl HandleLiveness for BTreeSet<i32> {
        fn handle_alive(&self, handle: i32) -> bool {
            self.contains(&handle)
        }
    }

    fn gate(values: &[i32]) -> BTreeSet<i32> {
        values.iter().copied().collect()
    }

    /// B 节：`gate=1 writes slot`／`gate receives handle arg`／`gate=0 no write`；null 句柄不过门。
    #[test]
    fn independent_save_gate_b_section() {
        let mut table = HandleValueTable::new();
        let live = gate(&[0x1234_0000]);
        let dead = gate(&[]);
        assert!(table.save_independent(&live, 0xAA, 0xBB, 0x1234_0000));
        assert_eq!(
            table.get(0xAA, 0xBB),
            Some(StoredHandle {
                value: 0x1234_0000,
                tag: TAG_INDEPENDENT_CORE
            })
        );
        assert!(!table.save_independent(&dead, 0xAA, 0xBC, 0x5678_0000));
        assert_eq!(table.get(0xAA, 0xBC), None);
        // 校验器 null 门：句柄 0 恒不过门。
        assert!(!table.save_independent(&live, 0xAA, 0xBD, 0));
        // H2：parentKey==0 桶查找失败，不落槽（活句柄亦然）。
        assert!(!table.save_independent(&live, 0, 0xBB, 0x1234_0000));
        assert_eq!(table.get(0, 0xBB), None);
        assert_eq!(table.write_log(), &[(0xAA, 0xBB, 0x1234_0000, 1)]);
    }

    /// F2 节：LoadUnit 存活门 0 → `0x0`；1 → `0xdead00`（存量原值）。
    #[test]
    fn independent_load_gate_f2_section() {
        let mut table = HandleValueTable::new();
        table.save_shared(0xB1, 0xB2, SharedHandleKind::FogState, 0x00DEAD00);
        let dead = gate(&[]);
        let live = gate(&[0x00DEAD00]);
        assert_eq!(table.load_independent(&dead, 0xB1, 0xB2), None);
        assert_eq!(table.load_independent(&live, 0xB1, 0xB2), Some(0x00DEAD00));
        // 无存量／parentKey==0 → null。
        assert_eq!(table.load_independent(&live, 0xB1, 0xB3), None);
        assert_eq!(table.load_independent(&live, 0, 0xB2), None);
    }

    /// F1 节：共享 Load tag 失配（请求 6／存量 3）→ `0x0`；6==6 → `0xc0ffee`。
    #[test]
    fn shared_load_tag_gate_f1_section() {
        let mut table = HandleValueTable::new();
        table.save_shared(0xA1, 0xA2, SharedHandleKind::Lightning, 0x00C0FFEE);
        assert_eq!(
            table.load_shared(0xA1, 0xA2, SharedHandleKind::FogState),
            None
        );
        assert_eq!(
            table.load_shared(0xA1, 0xA2, SharedHandleKind::Lightning),
            Some(0x00C0FFEE)
        );
    }

    /// B-5：共享 Save 不过类型门（全死门下独立核不写、共享核照写），写 `tag=6`。
    #[test]
    fn shared_save_bypasses_gate_b5_section() {
        let mut table = HandleValueTable::new();
        let dead = gate(&[]);
        assert!(!table.save_independent(&dead, 0xCC, 0xDD, 0x5678_0000));
        assert!(table.save_shared(0xCC, 0xDD, SharedHandleKind::FogState, 0x5678_0000));
        assert_eq!(
            table.get(0xCC, 0xDD),
            Some(StoredHandle {
                value: 0x5678_0000,
                tag: 6
            })
        );
        // 共享 Save 无 null 门：null 句柄值原样落槽（核体无 `test` 即 `push [ebp+0x10]`）。
        assert!(table.save_shared(0xCC, 0xDE, SharedHandleKind::TextTag, 0));
        assert_eq!(
            table.get(0xCC, 0xDE),
            Some(StoredHandle { value: 0, tag: 2 })
        );
    }

    /// A2 实测 tag 值与反查。
    #[test]
    fn shared_tags_a2_section() {
        let tags: Vec<i32> = SharedHandleKind::ALL.iter().map(|k| k.tag()).collect();
        assert_eq!(tags, [2, 3, 4, 5, 6]);
        assert_eq!(SharedHandleKind::FogState.tag(), 6);
        assert_eq!(SharedHandleKind::Ubersplat.tag(), 5);
        assert_eq!(SharedHandleKind::Image.tag(), 4);
        assert_eq!(SharedHandleKind::Lightning.tag(), 3);
        assert_eq!(SharedHandleKind::TextTag.tag(), 2);
        for tag in 2..=6 {
            assert_eq!(SharedHandleKind::from_tag(tag).map(|k| k.tag()), Some(tag));
        }
        assert_eq!(SharedHandleKind::from_tag(1), None);
        assert_eq!(SharedHandleKind::from_tag(7), None);
    }

    /// 67 型与 5 共享型同表：互相覆盖；67 型读不拒 tag、5 型读拒失配 tag。
    #[test]
    fn same_table_cross_type_semantics() {
        let mut table = HandleValueTable::new();
        let live = gate(&[0x100, 0x200]);
        assert!(table.save_independent(&live, 1, 1, 0x100));
        // 5 型读侧可拒：存量 tag=1 vs 请求 3 → null。
        assert_eq!(table.load_shared(1, 1, SharedHandleKind::Lightning), None);
        // 共享写覆盖同槽（tag=3）。
        table.save_shared(1, 1, SharedHandleKind::Lightning, 0x200);
        // 67 型读侧不拒：仍返回存量存活对象（不判型）。
        assert_eq!(table.load_independent(&live, 1, 1), Some(0x200));
        assert_eq!(
            table.load_shared(1, 1, SharedHandleKind::Lightning),
            Some(0x200)
        );
        assert_eq!(table.write_log(), &[(1, 1, 0x100, 1), (1, 1, 0x200, 3)]);
    }

    #[test]
    fn remove_and_flush() {
        let mut table = HandleValueTable::new();
        let live = gate(&[7, 8]);
        assert!(table.save_independent(&live, 1, 10, 7));
        assert!(table.save_independent(&live, 1, 20, 8));
        assert!(table.save_independent(&live, 2, 10, 7));
        assert!(table.remove(1, 10));
        assert!(!table.remove(1, 10));
        assert_eq!(table.get(1, 10), None);
        assert_eq!(table.get(2, 10).map(|s| s.value), Some(7));
        table.flush_parent(10);
        assert_eq!(table.get(2, 10), None);
        assert_eq!(table.get(1, 20).map(|s| s.value), Some(8));
        table.flush_child(1);
        assert!(table.is_empty());
        assert_eq!(table.len(), 0);
    }

    #[test]
    fn const_gate_null_never_alive() {
        assert!(ConstGate(true).handle_alive(1));
        assert!(!ConstGate(true).handle_alive(0), "null 句柄恒不过门");
        assert!(!ConstGate(false).handle_alive(1));
        assert!(!ConstGate(false).handle_alive(0));
    }
}
