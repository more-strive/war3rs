//! 游戏缓存／同步存储／哈希表＋存档句柄序列化域（E-0319 首批契约 H1–H6 消费；2026-12-02 G2-W
//! 纯消费写码窗）。
//!
//! 覆盖 122 名 native 的 headless 数据面（与 `evidence/summaries/e0319-cache-hashtable-emu.txt`
//! 90/90 真字节对拍）：
//! - [`hashtable`]（**H2/H3**）：`CHashtable` 双层 key、四标量分表、删/判/清；
//! - [`handle_store`]（**H4/H5**）：77 名句柄族统一值表、类型无关存活门、67 独立核心 `tag=1`
//!   与 5 共享核心 `tag=2..6` 的 tag 门；
//! - [`gamecache`]（**H6**）：`CGameCache` 双串键、五型分表、`SyncStored*` 发包队列条目与存档
//!   交界事件；
//! - [`container`]／[`turnsync`]（**C26–C28/C30**，E-0319 增补 Q8B-EV4 消费）：引擎哈希容器
//!   机械面（布局/装载门/清空站表）与回合同步存储 CTurnsSyncStore 域（泵链被调六件＋提供者
//!   0x1f 回灌）；
//! - [`container`] RTTI/slot1·slot2/自动倍增扩容（**C32/C33 前半**，E-0319 增补 Q8B-EV5 §②③
//!   前半消费）与 [`campaign_store`] 三层缓存布局＋新格式读写镜像（**C33 后半/C34**，Q8B-EV5
//!   §③④消费，同步补闭未决⑧）；
//! - [`turnsync`] SaveComplete 聚合门与 `CNetEventSaveComplete` vtable 订正（**C31**）、
//!   `CTurnsSyncStore` 三级 RTTI 继承链与 11 槽虚表（**C37**）、内联缓存初始化与两段无重释
//!   析构（**C38**）＝E-0319 增补 Q8B-EV5 §①⑦⑧消费。
//!
//! **H1**：名册与族分类的唯一权威表＝`evidence/summaries/e0319-cache-hashtable-static.txt` §1
//! （CACHE 45／HANDLE 77）；JASS 桥＝`script_runtime::cache_hashtable_natives`。
//!
//! 边界（勿越）：`RestoreUnit`（`0x6f1f3210`）不属本域（E-0319 勘正 K-4，归 E-0318）；
//! `SaveGameCache`／`ReloadGameCachesFromDisk` 的写档/读档体未取证（E-0080/E-0092 交界），本域
//! 只留交界事件记录；`SyncStored*` 只记 E-0210 发包队列条目，不展开 wire 与收侧。

pub mod campaign_store;
pub mod container;
pub mod gamecache;
pub mod handle_store;
pub mod hashtable;
pub mod turnsync;

use std::collections::BTreeMap;

pub use campaign_store::{
    campaign_reg_layout, decode_new_format_campaigns, encode_new_format_campaigns,
    mission_deserialize_plan, mission_find_or_create_step, mission_includes_string_table,
    mission_reg_layout, new_format_read_header_gate, new_format_read_name_oob_clamp,
    new_format_write_count_cap, CampaignWireEntry, CampaignWireError, MissionDeserializePlan,
    MissionSubtableSpec, MissionWireEntry, NewFormatReadGate, MISSION_STRING_MIN_VERSION,
    MISSION_SUBTABLES, NEW_FORMAT_NAME_CAP, STORE_VERSION_OFFSET, STRING_VALUE_CAP,
};
pub use container::{
    campaign_new_node_alloc_params, campaign_new_node_head_insert, hash_internal_new_step,
    hash_rehash_check, scalar_deleting_dtor_walk, CampaignNodeInit, ContainerClearOutcome,
    CountLoadOutcome, FindByNameOutcome, InternalNewPlan, NewNodeAllocParams, RecordInternAction,
    RehashCheckOutcome, ScalarDeletingDtorOutcome,
};
use gamecache::GameCache;
pub use gamecache::{
    CacheBoundaryEvent, StoredKind, StoredValue, SyncPayload, SyncStoreKind, SyncStoreRecord,
};
pub use handle_store::{
    ConstGate, HandleLiveness, HandleValueTable, SharedHandleKind, StoredHandle,
    TAG_INDEPENDENT_CORE,
};
pub use hashtable::{Hashtable, ScalarKind, ScalarValue};
pub use turnsync::{
    internal_destroy_base, internal_destroy_cache, internal_initialize,
    savecomplete_aggregate_step, savecomplete_bit7_lookup, savecomplete_packet_handle,
    savecomplete_trigger_args, turns_sync_store_reset, turns_sync_store_scalar_dtor,
    turns_sync_store_two_phase_dtor, AggregateOutcome, Bit7Slot, DataStoreBufferState,
    FlushSendOutcome, ProviderRefillOutcome, SaveCompleteTriggerSource, SaveMemberEntry,
    TurnsSyncResetOutcome, TurnsyncRttiRow, TwoPhaseDtorOutcome, TURNSYNC_VT_CHAIN,
};

/// `Hhashtable` 句柄基（产品面分域，同 timer/hevent/group… 先例）。
pub const HASHTABLE_HANDLE_BASE: i32 = 0xF000_0000_u32 as i32;
/// `Hgamecache` 句柄基。
pub const GAMECACHE_HANDLE_BASE: i32 = 0xF100_0000_u32 as i32;

/// E-0319 聚合根（供 `TickExecCore` 单一持有）。
#[derive(Debug, Clone, PartialEq)]
pub struct CacheHashtableState {
    /// hashtable 容器（键＝`InitHashtable` 产物句柄）。
    pub hashtables: BTreeMap<i32, Hashtable>,
    pub next_hashtable_handle: i32,
    /// 下一存储槽 id（对象 `+0x24`；`InitHashtable` 产物序，自 1 起）。
    pub next_slot_id: i32,
    /// gamecache 容器（键＝`InitGameCache` 产物句柄）。
    pub gamecaches: BTreeMap<i32, GameCache>,
    /// 名字注册表（`6f219980(ctx, name)`：同名复用同一表项）。
    pub gamecache_by_name: BTreeMap<String, i32>,
    pub next_gamecache_handle: i32,
    /// `SyncStored*` 发包队列（E-0210 发包链的本地记录面；条目序＝调用序）。
    pub sync_outbox: Vec<SyncStoreRecord>,
    /// 存档交界事件（`SaveGameCache`／`ReloadGameCachesFromDisk` 调用序）。
    pub boundary_events: Vec<CacheBoundaryEvent>,
}

impl Default for CacheHashtableState {
    fn default() -> Self {
        Self::new()
    }
}

impl CacheHashtableState {
    pub fn new() -> Self {
        CacheHashtableState {
            hashtables: BTreeMap::new(),
            next_hashtable_handle: HASHTABLE_HANDLE_BASE,
            next_slot_id: 1,
            gamecaches: BTreeMap::new(),
            gamecache_by_name: BTreeMap::new(),
            next_gamecache_handle: GAMECACHE_HANDLE_BASE,
            sync_outbox: Vec::new(),
            boundary_events: Vec::new(),
        }
    }

    /// `InitHashtable@0x6f1e74d0`：每次调用建新表（惰性建桶）并返回新句柄。
    pub fn init_hashtable(&mut self) -> i32 {
        let handle = self.next_hashtable_handle;
        self.next_hashtable_handle = self.next_hashtable_handle.wrapping_add(1);
        let slot_id = self.next_slot_id;
        self.next_slot_id = self.next_slot_id.wrapping_add(1);
        self.hashtables.insert(handle, Hashtable::new(slot_id));
        handle
    }

    /// hashtable 句柄解析（`6f1cf9d0`：null／未知 → 无对象）。
    pub fn hashtable(&self, handle: i32) -> Option<&Hashtable> {
        self.hashtables.get(&handle)
    }

    pub fn hashtable_mut(&mut self, handle: i32) -> Option<&mut Hashtable> {
        self.hashtables.get_mut(&handle)
    }

    /// `InitGameCache@0x6f1e73c0`：空名返 0（null）；同名复用同一表项；否则新建。
    pub fn init_game_cache(&mut self, name: &str) -> i32 {
        if name.is_empty() {
            return 0;
        }
        if let Some(&handle) = self.gamecache_by_name.get(name) {
            return handle;
        }
        let handle = self.next_gamecache_handle;
        self.next_gamecache_handle = self.next_gamecache_handle.wrapping_add(1);
        self.gamecaches.insert(handle, GameCache::new(name));
        self.gamecache_by_name.insert(name.to_string(), handle);
        handle
    }

    /// gamecache 句柄解析（`6f1cf890`：null／未知 → 无对象）。
    pub fn gamecache(&self, handle: i32) -> Option<&GameCache> {
        self.gamecaches.get(&handle)
    }

    pub fn gamecache_mut(&mut self, handle: i32) -> Option<&mut GameCache> {
        self.gamecaches.get_mut(&handle)
    }

    /// 追加一条 `SyncStored*` 发包队列条目（序号自增；本地命中取 Store 子码、未命中取 Clear 子码）。
    pub fn push_sync(
        &mut self,
        kind: SyncStoreKind,
        cache_name: &str,
        mission_key: &str,
        key: &str,
        had_stored: bool,
        payload: SyncPayload,
    ) -> usize {
        let seq = self.sync_outbox.len();
        self.sync_outbox.push(SyncStoreRecord {
            seq,
            kind,
            subcode: if had_stored {
                kind.subcode()
            } else {
                kind.clear_subcode()
            },
            cache_name: cache_name.to_string(),
            mission_key: mission_key.to_string(),
            key: key.to_string(),
            had_stored,
            payload,
        });
        seq
    }

    /// 追加一条存档交界事件。
    pub fn push_boundary(&mut self, event: CacheBoundaryEvent) {
        self.boundary_events.push(event);
    }

    /// 宿主收走发包队列（发送侧接线面；本期无消费者）。
    pub fn take_sync_outbox(&mut self) -> Vec<SyncStoreRecord> {
        std::mem::take(&mut self.sync_outbox)
    }

    /// 宿主收走交界事件。
    pub fn take_boundary_events(&mut self) -> Vec<CacheBoundaryEvent> {
        std::mem::take(&mut self.boundary_events)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_hashtable_distinct_handles_and_slot_ids() {
        let mut st = CacheHashtableState::new();
        let a = st.init_hashtable();
        let b = st.init_hashtable();
        assert_eq!((a, b), (HASHTABLE_HANDLE_BASE, HASHTABLE_HANDLE_BASE + 1));
        assert_eq!(st.hashtable(a).map(|h| h.slot_id), Some(1));
        assert_eq!(st.hashtable(b).map(|h| h.slot_id), Some(2));
        assert!(st.hashtable(0).is_none());
        assert_eq!(st.hashtables.len(), 2);
    }

    /// H6：`InitGameCache("")→0`；同名复用；异名分表。
    #[test]
    fn init_game_cache_empty_name_zero_and_name_dedup() {
        let mut st = CacheHashtableState::new();
        assert_eq!(st.init_game_cache(""), 0);
        let a = st.init_game_cache("Campaign");
        let b = st.init_game_cache("Campaign");
        let c = st.init_game_cache("Others");
        assert_eq!(a, GAMECACHE_HANDLE_BASE);
        assert_eq!(a, b, "名字注册去重：同名复用同一表项");
        assert_eq!(c, GAMECACHE_HANDLE_BASE + 1);
        assert_eq!(st.gamecaches.len(), 2);
        assert!(st.gamecache(0).is_none());
        assert_eq!(st.gamecache(a).map(|g| g.name.as_str()), Some("Campaign"));
    }

    #[test]
    fn sync_outbox_seq_and_boundary() {
        let mut st = CacheHashtableState::new();
        let gc = st.init_game_cache("C");
        let name = st.gamecache(gc).map(|g| g.name.clone()).unwrap();
        assert_eq!(
            st.push_sync(
                SyncStoreKind::Integer,
                &name,
                "m",
                "k",
                true,
                SyncPayload::Integer(3)
            ),
            0
        );
        assert_eq!(
            st.push_sync(
                SyncStoreKind::Str,
                &name,
                "m",
                "k",
                false,
                SyncPayload::Str(String::new())
            ),
            1
        );
        let out = st.take_sync_outbox();
        assert_eq!(out.len(), 2);
        assert_eq!((out[0].subcode, out[1].subcode), (0xa006b, 0xa0074));
        assert_eq!((out[0].had_stored, out[1].had_stored), (true, false));
        assert!(st.sync_outbox.is_empty());
        st.push_boundary(CacheBoundaryEvent::ReloadGameCachesFromDisk);
        assert_eq!(
            st.take_boundary_events(),
            vec![CacheBoundaryEvent::ReloadGameCachesFromDisk]
        );
    }

    /// `TickExecCore` 经 `Default` 构造时句柄基非零。
    #[test]
    fn default_matches_new() {
        let d = CacheHashtableState::default();
        assert_eq!(d, CacheHashtableState::new());
        assert_eq!(d.next_hashtable_handle, HASHTABLE_HANDLE_BASE);
        assert_eq!(d.next_gamecache_handle, GAMECACHE_HANDLE_BASE);
    }
}
