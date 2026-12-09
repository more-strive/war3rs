//! 场景对象批量同步 `FUN_6f368e90`——`CWorldFrameWar3::slot11`（帧宿主
//! `FUN_6f368480`）臂内驱动链的产品承载（E-0313 增补 INPUT-FHDRV-EV2 §A，
//! 落码契约 **C-EV2-1** 帧宿主面；2026-12-09 INPUT-FHDRV-W 纯消费写码窗，
//! 零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针）。
//!
//! # 证据锚（全部在库，零重复取证）
//!
//! - **主链定谳**（e0313j 摘要 §1；95/95）：slot11 臂内唯一 E8 站 `0x6f36884c`
//!   → `FUN_6f368e90`（场景对象批量同步主循环）→ 三已证队列逐项迭代 →
//!   `[vt+0x1a0]` slot104：
//!   - Unit 队 `[wf+0x5a4/+0x5a8]` @0x6f3691db → 0x6f36f2c0 → `FUN_6f370920`
//!     → @0x6f370a65（`CUnit::slot104` 0x6f680050 457 B，三圈槽
//!     `[+0x44/+0x278/+0x48]`）；
//!   - Destr 队 `[wf+0x5b4/+0x5b8]` @0x6f3691fe → 0x6f362900 → `FUN_6f36f950`
//!     → @0x6f36fc69（共享 slot104 0x6f637730 205 B，双圈槽 `[+0x44/+0x48]`）；
//!   - Item 队 `[wf+0x5c4/+0x5c8]` @0x6f36924e → 0x6f366d60 → `FUN_6f370160`
//!     → @0x6f37026b（同共享 slot104）；循环完毕清零。
//! - **五路 4CC 分拣 getter**（e0313j §1）：0x6f6a4440→`0x2b773364`（d3w+，
//!   CDestructable）、0x6f667470→`0x2b773375`（u3w+，CUnit）、0x6f63a8d0→
//!   `0x6974656d`（meti，CItem）、0x6f6bb1a0→`0x2b454950`（PIE+）、
//!   0x6f6bd090→`0x2b776768`（hgw+，CGhostImage）；收集至
//!   `[wf+0x5a4/+0x5a8]..[wf+0x5f4/+0x5f8]` 六待刷数组。
//! - **事件/位置变更旁路**（e0313j §1）：Unit `0x6f358580`→`0x6f361590`→
//!   @0x6f361649 `FUN_6f370920`；Destr `0x6f3584e0`→`0x6f3613d0`→@0x6f361480
//!   `FUN_6f36f950`；Item `0x6f358520`→`0x6f361510`→@0x6f361575 `FUN_6f370160`。
//! - **slot104 派发站分拣**（e0313j §1）：全 `.text` `[reg+0x1a0]` 恰 10 站——
//!   世界同步体 3 站（0x6f370a65/0x6f36fc69/0x6f37026b）、slot96 自调 3 站、
//!   异类 4 站（D3D8 COM ×3／CAbility 链 ×1）。圈槽域事实单一源=
//!   [`crate::game_input::layout_anchors::world_render_boundary`]。
//! - **贴地机制本体**＝e0264 增补系已档（SELREFRESH-W R143 消费注记七已落
//!   `render/selection_circle*`）；slot104 体内部与圈槽写＝世界渲染/选圈窗
//!   面——本模块**零 render/ 触碰**，承载止于 slot104 派发边界日志。
//!
//! # 边界（未证不实现）
//!
//! - **残沿三路**：`[wf+0x5d4/+0x5e4/+0x5f4]` 待刷数组的消费体
//!   （0x6f361f80/0x6f366ac0/0x6f364d40）归世界渲染/选圈窗（INPUT-FHDRV-EV2
//!   §H.2）——本面只计数不清派发（[`SceneSyncEvent::ResidualQueueSkipped`]）；
//!   PIE+/CGhostImage 两 getter 与三队列的逐位配对未证＝不记 getter 锚。
//! - 六数组位与五 getter 的满配对未证（五型六数组）——类型映射只记已证
//!   三路；`queue_residual` 只按队列位收集。
//! - 待刷数组的引擎侧填充体（场景对象遍历段）未逐句＝收集面显式输入
//!   （[`SceneBatchSyncState::queue_unit`] 等三路＋[`queue_residual`]）。
//! - slot104 同步体（FUN_6f370920/6f36f950/6f370160）体级＝未转录（e0313j
//!   只钉体界调用站）——派发即日志，不模拟同步效果。

use super::*;

/// 已证三路世界实体类型（getter/队列/slot104 站全锚在案）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SceneSyncKind {
    /// CUnit（getter 0x6f667470→`0x2b773375`；队列 `[wf+0x5a4]`）。
    Unit,
    /// CDestructable（getter 0x6f6a4440→`0x2b773364`；队列 `[wf+0x5b4]`）。
    Destructable,
    /// CItem（getter 0x6f63a8d0→`0x6974656d`；队列 `[wf+0x5c4]`）。
    Item,
}

impl SceneSyncKind {
    /// 4CC getter 体锚（e0313j §1 五行；PIE+/hgw+ 两 getter 类型配对未证不列）。
    pub const fn getter(self) -> u32 {
        match self {
            Self::Unit => 0x6f66_7470,
            Self::Destructable => 0x6f6a_4440,
            Self::Item => 0x6f63_a8d0,
        }
    }

    /// getter 返回 4CC。
    pub const fn fourcc(self) -> u32 {
        match self {
            Self::Unit => 0x2b77_3375,
            Self::Destructable => 0x2b77_3364,
            Self::Item => 0x6974_656d,
        }
    }

    /// 待刷队列数据域 wf 偏移（`[wf+0x5a4]` 形）。
    pub const fn queue_data_off(self) -> u32 {
        match self {
            Self::Unit => 0x5a4,
            Self::Destructable => 0x5b4,
            Self::Item => 0x5c4,
        }
    }

    /// 待刷队列计数域 wf 偏移（`[wf+0x5a8]` 形）。
    pub const fn queue_count_off(self) -> u32 {
        self.queue_data_off() + 4
    }

    /// 逐项迭代站（FUN_6f368e90 内三队迭代 head）。
    pub const fn iter_site(self) -> u32 {
        match self {
            Self::Unit => 0x6f36_91db,
            Self::Destructable => 0x6f36_91fe,
            Self::Item => 0x6f36_924e,
        }
    }

    /// 迭代 wrapper（0x6f36f2c0/0x6f362900/0x6f366d60）。
    pub const fn iter_wrapper(self) -> u32 {
        match self {
            Self::Unit => 0x6f36_f2c0,
            Self::Destructable => 0x6f36_2900,
            Self::Item => 0x6f36_6d60,
        }
    }

    /// 同步体（slot104 调用者）。
    pub const fn sync_body(self) -> u32 {
        match self {
            Self::Unit => 0x6f37_0920,
            Self::Destructable => 0x6f36_f950,
            Self::Item => 0x6f37_0160,
        }
    }

    /// 同步体内 slot104 调用站（`call [eax+0x1a0]`）。
    pub const fn slot104_site(self) -> u32 {
        match self {
            Self::Unit => 0x6f37_0a65,
            Self::Destructable => 0x6f36_fc69,
            Self::Item => 0x6f37_026b,
        }
    }

    /// slot104 体锚与圈槽域（单一源=layout_anchors::world_render_boundary；
    /// CUnit 三圈槽 `[+0x44/+0x278/+0x48]`，共享双圈槽 `[+0x44/+0x48]`）。
    pub const fn slot104_body(self) -> u32 {
        match self {
            Self::Unit => {
                crate::game_input::layout_anchors::world_render_boundary::FN_CUNIT_SLOT104
            }
            Self::Destructable | Self::Item => {
                crate::game_input::layout_anchors::world_render_boundary::FN_CSELECTABLE_SLOT104
            }
        }
    }

    /// 旁路链两站（事件/位置变更旁路；0x6f358580→0x6f361590 形）。
    pub const fn bypass_chain(self) -> [u32; 2] {
        match self {
            Self::Unit => [0x6f35_8580, 0x6f36_1590],
            Self::Destructable => [0x6f35_84e0, 0x6f36_13d0],
            Self::Item => [0x6f35_8520, 0x6f36_1510],
        }
    }

    /// 旁路同步体调用站（@0x6f361649/0x6f361480/0x6f361575）。
    pub const fn bypass_call_site(self) -> u32 {
        match self {
            Self::Unit => 0x6f36_1649,
            Self::Destructable => 0x6f36_1480,
            Self::Item => 0x6f36_1575,
        }
    }
}

/// 一条批量同步日志（槽 11 臂内每帧整体替换；投影=chain 级
/// `scene_sync_journal`）。
#[derive(Debug, Clone, PartialEq)]
pub enum SceneSyncEvent {
    /// 批同步进入（slot11 臂内唯一 E8 站 `0x6f36884c` → `FUN_6f368e90`）。
    BatchStarted,
    /// 五路 4CC 分拣收集一条（已证三路：getter 锚＋4CC＋队列域）。
    Collected {
        getter: u32,
        fourcc: u32,
        queue_data_off: u32,
        handle: u32,
    },
    /// 残沿队列收集一条（0x5d4/0x5e4/0x5f4；getter/4CC 配对未证不记）。
    ResidualCollected { queue_data_off: u32, handle: u32 },
    /// 已证队列 slot104 派发（迭代站→wrapper→同步体→slot104 站；圈槽域=
    /// slot104 体锚）。
    Slot104Dispatch {
        kind: SceneSyncKind,
        handle: u32,
        iter_site: u32,
        iter_wrapper: u32,
        sync_body: u32,
        slot104_site: u32,
        slot104_body: u32,
    },
    /// 残沿队列不派发（消费体=世界渲染窗沿留锚；只报计数）。
    ResidualQueueSkipped {
        queue_data_off: u32,
        count: usize,
        consumer: u32,
    },
    /// 事件/位置变更旁路即时同步（两站链→同步体调用站；不入队列）。
    BypassDispatch {
        kind: SceneSyncKind,
        handle: u32,
        bypass_chain: [u32; 2],
        bypass_call_site: u32,
        sync_body: u32,
        slot104_body: u32,
    },
    /// 队列清零（循环完毕清零；六队列计数域全零）。
    QueuesCleared,
}

/// 残沿三路待刷队列（数据域 wf 偏移 → 消费体锚；INPUT-FHDRV-EV2 §H.2，
/// 归世界渲染/选圈窗——本面只收集计数）。
pub const PENDING_CONSUMERS_RESIDUAL: [(u32, u32); 3] = [
    (0x5d4, 0x6f36_1f80),
    (0x5e4, 0x6f36_6ac0),
    (0x5f4, 0x6f36_4d40),
];

/// 六待刷队列（`[wf+0x5a4/+0x5a8]..[wf+0x5f4/+0x5f8]`，步长 0x10）＋收集期
/// 与帧内两域日志。收集=显式输入（引擎侧场景对象遍历填充体未逐句）；批同步=
/// 槽 11 臂内站序（drive.rs 接线）。
#[derive(Debug, Default)]
pub struct SceneBatchSyncState {
    /// 已证三路队列句柄收集（键=类型；引擎序=Unit→Destr→Item 迭代）。
    proven: [Vec<u32>; 3],
    /// 残沿三路队列句柄收集（键=队列位 0..2 ↔ 0x5d4/0x5e4/0x5f4）。
    residual: [Vec<u32>; 3],
    /// 收集期日志（入队/旁路显式动作追加；`take_collection_log` 排空）。
    collection_log: Vec<SceneSyncEvent>,
    /// 本帧批量同步日志（run_batch 整体替换）。
    journal: Vec<SceneSyncEvent>,
}

impl SceneBatchSyncState {
    /// 入队一条已证类型（getter 锚随日志；引擎批同步前收集）。
    pub fn queue_push(&mut self, kind: SceneSyncKind, handle: u32) {
        self.collection_log.push(SceneSyncEvent::Collected {
            getter: kind.getter(),
            fourcc: kind.fourcc(),
            queue_data_off: kind.queue_data_off(),
            handle,
        });
        self.proven[match kind {
            SceneSyncKind::Unit => 0,
            SceneSyncKind::Destructable => 1,
            SceneSyncKind::Item => 2,
        }]
        .push(handle);
    }

    /// 残沿队列收集一条（`index` 0..2 ↔ `[wf+0x5d4/0x5e4/0x5f4]`；getter
    /// 配对未证＝只记队列域）。
    pub fn queue_residual(&mut self, index: usize, handle: u32) {
        let off = PENDING_CONSUMERS_RESIDUAL[index].0;
        self.collection_log.push(SceneSyncEvent::ResidualCollected {
            queue_data_off: off,
            handle,
        });
        self.residual[index].push(handle);
    }

    /// 事件/位置变更旁路即时同步（两站链→同步体调用站；不经队列——旁路
    /// 是独立驱动链 0x6f358580→0x6f361590 等，不在 slot11 批循环内）。
    pub fn bypass_sync(&mut self, kind: SceneSyncKind, handle: u32) {
        self.collection_log.push(SceneSyncEvent::BypassDispatch {
            kind,
            handle,
            bypass_chain: kind.bypass_chain(),
            bypass_call_site: kind.bypass_call_site(),
            sync_body: kind.sync_body(),
            slot104_body: kind.slot104_body(),
        });
    }

    /// 本帧批量同步（FUN_6f368e90 站级承载；槽 11 臂内调用——drive.rs）：
    /// BatchStarted → 已证三队列按引擎序逐项 slot104 派发 → 残沿三队列
    /// 计数申报 → 六队列清零。帧内日志整体替换（收集期日志不受影响）。
    pub fn run_batch(&mut self) {
        self.journal.clear();
        self.journal.push(SceneSyncEvent::BatchStarted);
        for (qi, handles) in self.proven.iter_mut().enumerate() {
            let kind = match qi {
                0 => SceneSyncKind::Unit,
                1 => SceneSyncKind::Destructable,
                _ => SceneSyncKind::Item,
            };
            for handle in handles.drain(..) {
                self.journal.push(SceneSyncEvent::Slot104Dispatch {
                    kind,
                    handle,
                    iter_site: kind.iter_site(),
                    iter_wrapper: kind.iter_wrapper(),
                    sync_body: kind.sync_body(),
                    slot104_site: kind.slot104_site(),
                    slot104_body: kind.slot104_body(),
                });
            }
        }
        for (index, handles) in self.residual.iter_mut().enumerate() {
            let (off, consumer) = PENDING_CONSUMERS_RESIDUAL[index];
            let count = handles.len();
            handles.clear();
            self.journal.push(SceneSyncEvent::ResidualQueueSkipped {
                queue_data_off: off,
                count,
                consumer,
            });
        }
        self.journal.push(SceneSyncEvent::QueuesCleared);
    }

    /// 本帧批量同步日志（只读投影；每帧整体替换）。
    pub fn journal(&self) -> &[SceneSyncEvent] {
        &self.journal
    }

    /// 收集期日志（只读投影；入队/旁路追加）。
    pub fn collection_log(&self) -> &[SceneSyncEvent] {
        &self.collection_log
    }

    /// 排空收集期日志（审计读取面）。
    pub fn take_collection_log(&mut self) -> Vec<SceneSyncEvent> {
        std::mem::take(&mut self.collection_log)
    }
}

impl WorldEntryChain {
    /// 批量同步状态显式输入面（入队/旁路/run_batch）。
    pub fn scene_sync_state(&mut self) -> &mut SceneBatchSyncState {
        &mut self.scene_sync
    }

    /// 最近一次 `frame` 的批量同步日志（未驱动帧=空；每帧整体替换）。
    pub fn scene_sync_journal(&self) -> &[SceneSyncEvent] {
        self.scene_sync.journal()
    }
}
