//! 角层按屏序列编排（E-0306 增补节＋**增补二「全非联机屏角层序列编排消费契约（定稿）」第 2 条**，
//! 2026-12-01 菜单写码窗 M12；纯消费零新取证）。
//!
//! 证据契约（全部在库；机械验收向量出自 `evidence/summaries/e0306c-screens-seq-emu.txt` E 节）：
//! - **层号勘正**（事实㉒ E3）：`0=Background(+0x190)`、`1=TopLeft(+0x194)`、`2=TopRight(+0x198)`、
//!   `4=双角层 (1..=2)`；显隐体 `FUN_6f2e9790` 层 `4` 遍历 `0..=2` **全三层**（与核 `FUN_6f2e9660` 不同）。
//! - **接续门**（事实⑯㉒ E2/E7）：`FUN_6f2e9660` 在 `cont != 0` 时写 `CGlueMgr` `{+0x19c,+0x1a0,+0x1a4}`，
//!   并将回调 `FUN_6f2aebe0` 挂在时长较大（并列取先遍历 TopLeft）的那层内容精灵上；播完先清精灵回调再过门
//!   `cont_obj == current_screen_obj ∧ screen_id != 0x11 ∧ Some(screen_id) == current`；`SetScreen`/清屏立即复位防过期触发。
//! - **8 个非联机核心屏全表**（事实㉓ E4–E7）：
//!   `MainMenu(2)`、`Options(3)`、`SinglePlayer(4)`、`Skirmish(5)`、`CustomCampaign(6)`、
//!   `Campaign(7)`、`ViewReplay(13)`、`LoadSaved(14)` 的入场、子面板切换与退场（含离开屏 2 层 2 `{6,1}`、
//!   Campaign 收放角层与显隐）。
//! - **显式边界**：Battle.net 屏族按用户令 P3 后置不接（**LAN 四屏 8/9/10/11 已随 E-0325 前置解锁接入**，
//!   2026-12-03 对版窗）；`CEventTimer` 真实秒墙钟驱动
//!   按契约注记维持显式边界（本模块返回媒体秒时长与 timer tag，不猜测同步步进泵的墙钟耦合）。

use crate::glue::screenmgr::GlueMgr;
use crate::glue::seqreq::{
    sequence_id_set, MediaSeqMeta, QueueEndOutcome, SequenceQueue, SpriteRng, SubmitOutcome,
    FLAG_ENQUEUE, FLAG_REPLACE,
};
use crate::model::MdlxModel;

/// 层号定义（E-0306 事实㉒ E3 勘正：`+0x190 + layer * 4`）。
pub const LAYER_BACKGROUND: u8 = 0;
pub const LAYER_TOP_LEFT: u8 = 1;
pub const LAYER_TOP_RIGHT: u8 = 2;
/// `FUN_6f2e9660` 序列核：层 `1..=2` 双角层；`FUN_6f2e9790` 显隐体：层 `0..=2` 全三层。
pub const LAYER_CORNERS: u8 = 4;

/// 全部 8 个非联机核心屏枚举号（E-0306 事实㉓ E4）。
pub const MM_SCREEN: u8 = 2;
pub const OPTIONS_SCREEN: u8 = 3;
pub const SINGLE_PLAYER_SCREEN: u8 = 4;
pub const SKIRMISH_SCREEN: u8 = 5;
pub const CUSTOM_CAMPAIGN_SCREEN: u8 = 6;
pub const CAMPAIGN_SCREEN: u8 = 7;
pub const VIEW_REPLAY_SCREEN: u8 = 13;
pub const LOAD_SAVED_SCREEN: u8 = 14;
/// 局域网四屏枚举号（E-0323 事实⑥：`8 LMJoin / 9 LMCreate / 10 LMLoad / 11 GameChatroom`）。
pub const LM_JOIN_SCREEN: u8 = 8;
pub const LM_CREATE_SCREEN: u8 = 9;
pub const LM_LOAD_SCREEN: u8 = 10;
pub const GAME_CHATROOM_SCREEN: u8 = 11;

/// 装载与主菜单常用请求 id（事实⑧⑩㉓）。
pub const LOAD_REQUEST_IDS: [u32; 1] = [2];
pub const LOAD_REQUEST_FLAG: u32 = FLAG_REPLACE;
pub const MM_ENTRY_IDS: [u32; 2] = [6, 0];
pub const MM_ENTRY_FLAG: u32 = FLAG_REPLACE;
pub const MM_RESIDENT_IDS: [u32; 2] = [6, 2];
pub const MM_RESIDENT_FLAG: u32 = FLAG_ENQUEUE;

/// 逐媒体序列的胶合词表 id 集（按事实⑲ B1 升序排序）。
pub fn sequence_id_sets(model: &MdlxModel) -> Vec<Option<Vec<u32>>> {
    model
        .sequences
        .iter()
        .map(|s| sequence_id_set(&s.name))
        .collect()
}

/// 三层显隐命令（`FUN_6f2e9790` 消费形）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerCommand {
    /// 层 `4` 遍历 `0..=2` 全三层，单层 `0/1/2` 写对应层。
    ShowLayer { layer: u8, visible: bool },
}

/// 一帧单角层的序列推进裁决。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameAction {
    /// 保持当前序列（钟照常推进）。
    Keep,
    /// 切换活动序列到该媒体序列号（调用方重置序列钟与蒙皮姿态）。
    Switch(usize),
}

/// 单角层运行态（封装单层 `SequenceQueue`＋`MediaSeqMeta`＋`SpriteRng`）。
#[derive(Debug, Clone, PartialEq)]
pub struct CornerLayerSeq {
    label: String,
    meta: Vec<MediaSeqMeta>,
    queue: SequenceQueue,
    rng: SpriteRng,
    pub current: Option<usize>,
    last_screen: Option<u8>,
}

impl CornerLayerSeq {
    /// 从完整序列元数据建态并施加装载请求 `{2}` 旗 0（事实⑧）。
    pub fn from_meta(label: impl Into<String>, meta: Vec<MediaSeqMeta>) -> Self {
        let label = label.into();
        let mut queue = SequenceQueue::new();
        let mut rng = SpriteRng::default();
        let outcome = queue.submit(&LOAD_REQUEST_IDS, LOAD_REQUEST_FLAG, &meta, &mut rng);
        let current = queue.resolve_active(&meta, &mut rng);
        println!(
            "SEQ-REQUEST layer={} stage=load ids={:?} flag={} outcome={:?} head={:?} (E-0306 事实⑧/⑲)",
            label, LOAD_REQUEST_IDS, LOAD_REQUEST_FLAG, outcome, current
        );
        Self {
            label,
            meta,
            queue,
            rng,
            current,
            last_screen: None,
        }
    }

    /// 兼容旧签名的便捷构造（从纯 id 集构造默认非循环 `weight=1.0` 元数据）。
    pub fn new(label: impl Into<String>, id_sets: Vec<Option<Vec<u32>>>) -> Self {
        let meta = id_sets
            .into_iter()
            .map(|ids| MediaSeqMeta {
                ids,
                weight: 1.0,
                duration_sec: 1.0,
                non_looping: true,
            })
            .collect();
        Self::from_meta(label, meta)
    }

    /// 每帧单层推进（屏 2 进场沿＋队头播完推进）。
    pub fn frame_step(&mut self, screen: Option<u8>, head_ended: bool) -> FrameAction {
        let entered = screen == Some(MM_SCREEN) && self.last_screen != Some(MM_SCREEN);
        self.last_screen = screen;
        if entered {
            let e = self
                .queue
                .submit(&MM_ENTRY_IDS, MM_ENTRY_FLAG, &self.meta, &mut self.rng);
            let r = self.queue.submit(
                &MM_RESIDENT_IDS,
                MM_RESIDENT_FLAG,
                &self.meta,
                &mut self.rng,
            );
            let head = self.queue.resolve_active(&self.meta, &mut self.rng);
            println!(
                "SEQ-REQUEST layer={} stage=mm-entry ids={:?} flag={} outcome={:?} / ids={:?} flag={} outcome={:?} depth={} (E-0306 事实⑩/⑲)",
                self.label, MM_ENTRY_IDS, MM_ENTRY_FLAG, e, MM_RESIDENT_IDS, MM_RESIDENT_FLAG, r, self.queue.depth()
            );
            if let Some(h) = head {
                self.current = Some(h);
                return FrameAction::Switch(h);
            }
        }
        if head_ended {
            let prev = self.current;
            match self.queue.on_sequence_ended(&self.meta) {
                QueueEndOutcome::Advanced | QueueEndOutcome::LoopReselect => {
                    if let Some(next) = self.queue.resolve_active(&self.meta, &mut self.rng) {
                        if Some(next) != prev {
                            self.current = Some(next);
                            println!(
                                "SEQ-CONTINUE layer={} from={:?} to={:?} depth={} (E-0306 事实⑮/㉑)",
                                self.label,
                                prev,
                                Some(next),
                                self.queue.depth()
                            );
                            return FrameAction::Switch(next);
                        }
                    }
                }
                QueueEndOutcome::CompletedHold | QueueEndOutcome::Empty => {}
            }
        }
        FrameAction::Keep
    }

    pub fn queue(&self) -> &SequenceQueue {
        &self.queue
    }
}

/// 全非联机 8 屏三层角层序列编排器（E-0306 增补二事实㉒㉓）。
///
/// 统一持有 TopLeft(1)／TopRight(2) 两角层的队列与元数据、三层显隐位 `[BG, TL, TR]`、
/// 全局 RNG、以及挂接在内容精灵上的接续回调层归属。
#[derive(Debug, Clone)]
pub struct CornerSeqOrchestrator {
    meta: [Vec<MediaSeqMeta>; 2],
    queues: [SequenceQueue; 2],
    current: [Option<usize>; 2],
    rng: SpriteRng,
    /// 三层显隐状态：`[0=Background, 1=TopLeft, 2=TopRight]`（事实㉒ `FUN_6f2e9790`）。
    layer_visible: [bool; 3],
    /// 当前挂有接续回调 `FUN_6f2aebe0` 的层号（`Some(1)` TopLeft 或 `Some(2)` TopRight）。
    continuation_layer: Option<u8>,
    /// 窗口帧沿追踪状态（不参与直调 API）。
    win_last_screen: Option<u8>,
    win_last_options_tab: Option<u8>,
    win_last_realm_visible: bool,
    /// SinglePlayer 档案状态（默认 `true` 进入单人主面板；无档案支由 `enter_single_player(mgr, false)` 覆盖）。
    pub sp_has_profile: bool,
}

impl CornerSeqOrchestrator {
    /// 以 TopLeft(1) 与 TopRight(2) 两模型元数据初始化，并施加装载请求 `{2}` 旗 0（Stand）。
    pub fn new(tl_meta: Vec<MediaSeqMeta>, tr_meta: Vec<MediaSeqMeta>) -> Self {
        let mut orch = Self {
            meta: [tl_meta, tr_meta],
            queues: [SequenceQueue::new(), SequenceQueue::new()],
            current: [None, None],
            rng: SpriteRng::default(),
            layer_visible: [true, true, true],
            continuation_layer: None,
            win_last_screen: None,
            win_last_options_tab: None,
            win_last_realm_visible: false,
            sp_has_profile: true,
        };
        for slot in 0..2 {
            let outcome = orch.queues[slot].submit(
                &LOAD_REQUEST_IDS,
                LOAD_REQUEST_FLAG,
                &orch.meta[slot],
                &mut orch.rng,
            );
            orch.current[slot] = orch.queues[slot].resolve_active(&orch.meta[slot], &mut orch.rng);
            let name = if slot == 0 { "TopLeft" } else { "TopRight" };
            println!(
                "SEQ-REQUEST layer={name} stage=load ids={:?} flag={} outcome={:?} head={:?} (E-0306 事实⑧/⑲)",
                LOAD_REQUEST_IDS, LOAD_REQUEST_FLAG, outcome, orch.current[slot]
            );
        }
        orch
    }

    fn slot_index(layer: u8) -> Option<usize> {
        match layer {
            LAYER_TOP_LEFT => Some(0),
            LAYER_TOP_RIGHT => Some(1),
            _ => None,
        }
    }

    /// 读取单角层当前活动媒体序列号。
    pub fn current_seq(&self, layer: u8) -> Option<usize> {
        Self::slot_index(layer).and_then(|i| self.current[i])
    }

    /// 读取单角层队列（审计面）。
    pub fn queue(&self, layer: u8) -> &SequenceQueue {
        let idx = Self::slot_index(layer).expect("layer must be TopLeft(1) or TopRight(2)");
        &self.queues[idx]
    }

    /// 三层显隐位 `[Background(0), TopLeft(1), TopRight(2)]`。
    pub fn layer_visible(&self) -> [bool; 3] {
        self.layer_visible
    }

    /// 当前挂有 `FUN_6f2aebe0` 接续回调的层号。
    pub fn continuation_layer(&self) -> Option<u8> {
        self.continuation_layer
    }

    /// 显隐体 `FUN_6f2e9790`（事实㉒ E3：层 `4` 覆盖 `0..=2` 全三层，单层覆盖 `0/1/2`）。
    pub fn apply_show(&mut self, cmd: LayerCommand) {
        let LayerCommand::ShowLayer { layer, visible } = cmd;
        if layer == LAYER_CORNERS {
            self.layer_visible = [visible, visible, visible];
        } else if (layer as usize) < self.layer_visible.len() {
            self.layer_visible[layer as usize] = visible;
        }
    }

    /// 三层序列核 `FUN_6f2e9660`（事实⑯㉒）：
    /// - `layer == 4`：依次跑 TopLeft(1)、TopRight(2)，返回两层时长较大者；
    /// - `layer == 1 | 2`：跑对应单层；
    /// - `cont_tag == Some(tag)`：在 `mgr` 登记 `{+0x19c,+0x1a0,+0x1a4}`，并将回调挂在时长较大
    ///   （并列取先遍历 TopLeft）的那层内容精灵上。
    pub fn request_core(
        &mut self,
        mgr: Option<&mut GlueMgr>,
        layer: u8,
        ids: &[u32],
        flag: u32,
        cont_tag: Option<u32>,
    ) -> f32 {
        let targets: &[u8] = match layer {
            LAYER_CORNERS => &[LAYER_TOP_LEFT, LAYER_TOP_RIGHT],
            LAYER_TOP_LEFT => &[LAYER_TOP_LEFT],
            LAYER_TOP_RIGHT => &[LAYER_TOP_RIGHT],
            _ => return 0.0,
        };
        let mut best_dur = -1.0_f32;
        let mut best_layer: Option<u8> = None;
        for &l in targets {
            let Some(slot) = Self::slot_index(l) else {
                continue;
            };
            let out = self.queues[slot].submit(ids, flag, &self.meta[slot], &mut self.rng);
            self.current[slot] = self.queues[slot].resolve_active(&self.meta[slot], &mut self.rng);
            let dur = match out {
                SubmitOutcome::Submitted { duration_sec, .. } => duration_sec,
                SubmitOutcome::NoMatch => 0.0,
            };
            // 并列取先遍历层（`>` 非 `>=`——事实⑯：并列时 TopLeft 获挂回调）。
            if dur > best_dur {
                best_dur = dur;
                best_layer = Some(l);
            }
        }
        if let (Some(tag), Some(m), Some(cb_layer)) = (cont_tag, mgr, best_layer) {
            if m.arm_sequence_continuation(tag).is_some() {
                self.continuation_layer = Some(cb_layer);
            }
        }
        best_dur.max(0.0)
    }

    // ─────────────────────────
    // 8 个非联机核心屏状态机（事实㉓ 全表）
    // ─────────────────────────

    /// 非联机核心屏入场（slot30；覆盖屏 2/3/4/5/6/7/13/14）。
    pub fn enter_screen(&mut self, mgr: &mut GlueMgr, screen: u8) -> f32 {
        match screen {
            // MainMenu(2): FUN_6f2e3a50 -> 层4 {6,0} f0(cont,0x18) -> {6,2} f1
            MM_SCREEN => {
                let d =
                    self.request_core(Some(mgr), LAYER_CORNERS, &[6, 0], FLAG_REPLACE, Some(0x18));
                self.request_core(None, LAYER_CORNERS, &[6, 2], FLAG_ENQUEUE, None);
                d
            }
            // Options(3): FUN_6f29b650 -> 层4 {23,0} f0(cont,0x15) -> {23,2} f1
            OPTIONS_SCREEN => {
                let d =
                    self.request_core(Some(mgr), LAYER_CORNERS, &[23, 0], FLAG_REPLACE, Some(0x15));
                self.request_core(None, LAYER_CORNERS, &[23, 2], FLAG_ENQUEUE, None);
                d
            }
            // SinglePlayer(4): FUN_6f2e3b40（默认走 sp_has_profile）
            SINGLE_PLAYER_SCREEN => self.enter_single_player(mgr, self.sp_has_profile),
            // Skirmish(5): FUN_6f2e3b80 -> 层4 {8,0} f0(cont,2) -> {8,2} f1
            SKIRMISH_SCREEN => {
                let d = self.request_core(Some(mgr), LAYER_CORNERS, &[8, 0], FLAG_REPLACE, Some(2));
                self.request_core(None, LAYER_CORNERS, &[8, 2], FLAG_ENQUEUE, None);
                d
            }
            // CustomCampaign(6): FUN_6f2e3810 -> 层4 {15,0} f0(cont,8) -> {15,2} f1
            CUSTOM_CAMPAIGN_SCREEN => {
                let d =
                    self.request_core(Some(mgr), LAYER_CORNERS, &[15, 0], FLAG_REPLACE, Some(8));
                self.request_core(None, LAYER_CORNERS, &[15, 2], FLAG_ENQUEUE, None);
                d
            }
            // Campaign(7): FUN_6f2e37c0 -> FUN_6f2e9640(层4,{1}) f0 -> 层4 {2,4} f1（收出角层）
            CAMPAIGN_SCREEN => {
                let d = self.request_core(None, LAYER_CORNERS, &[1], FLAG_REPLACE, None);
                self.request_core(None, LAYER_CORNERS, &[2, 4], FLAG_ENQUEUE, None);
                d
            }
            // ViewReplay(13): FUN_6f2e3be0 -> 层4 {15,0} f0(cont,9) -> {15,2} f1
            VIEW_REPLAY_SCREEN => {
                let d =
                    self.request_core(Some(mgr), LAYER_CORNERS, &[15, 0], FLAG_REPLACE, Some(9));
                self.request_core(None, LAYER_CORNERS, &[15, 2], FLAG_ENQUEUE, None);
                d
            }
            // LoadSaved(14): FUN_6f2e38d0 -> 层4 {15,0} f0(cont,8) -> {15,2} f1
            LOAD_SAVED_SCREEN => {
                let d =
                    self.request_core(Some(mgr), LAYER_CORNERS, &[15, 0], FLAG_REPLACE, Some(8));
                self.request_core(None, LAYER_CORNERS, &[15, 2], FLAG_ENQUEUE, None);
                d
            }
            // LocalMultiplayerJoin(8): FUN_6f2e3990 -> 层4 {0xe,0} f0(cont,0xc) -> {0xe,2} f1（E-0323⑥）
            LM_JOIN_SCREEN => {
                let d = self.request_core(
                    Some(mgr),
                    LAYER_CORNERS,
                    &[0x0e, 0],
                    FLAG_REPLACE,
                    Some(0x0c),
                );
                self.request_core(None, LAYER_CORNERS, &[0x0e, 2], FLAG_ENQUEUE, None);
                d
            }
            // LocalMultiplayerCreate(9): FUN_6f2e3930 -> 层4 {0xf,0} f0(cont,9) -> {0xf,2} f1（E-0323⑥）
            LM_CREATE_SCREEN => {
                let d =
                    self.request_core(Some(mgr), LAYER_CORNERS, &[0x0f, 0], FLAG_REPLACE, Some(9));
                self.request_core(None, LAYER_CORNERS, &[0x0f, 2], FLAG_ENQUEUE, None);
                d
            }
            // LocalMultiplayerLoad(10): FUN_6f2e39f0 -> 层4 {0xf,0} f0(cont,6) -> {0xf,2} f1（E-0323⑥）
            LM_LOAD_SCREEN => {
                let d =
                    self.request_core(Some(mgr), LAYER_CORNERS, &[0x0f, 0], FLAG_REPLACE, Some(6));
                self.request_core(None, LAYER_CORNERS, &[0x0f, 2], FLAG_ENQUEUE, None);
                d
            }
            // GameChatroom(11): FUN_6f2e3870 -> 层4 {0xb,0} f0(cont,0xf) -> {0xb,2} f1（E-0323⑥）
            GAME_CHATROOM_SCREEN => {
                let d = self.request_core(
                    Some(mgr),
                    LAYER_CORNERS,
                    &[0x0b, 0],
                    FLAG_REPLACE,
                    Some(0x0f),
                );
                self.request_core(None, LAYER_CORNERS, &[0x0b, 2], FLAG_ENQUEUE, None);
                d
            }
            _ => 0.0,
        }
    }

    /// 屏 2 MainMenu RealmSelection 子面板开/关（`FUN_6f2af360`，全走层 1 TopLeft）。
    pub fn set_main_menu_realm_select(&mut self, open: bool) -> f32 {
        if open {
            let d = self.request_core(None, LAYER_TOP_LEFT, &[24, 0], FLAG_REPLACE, None);
            // 真实站 0x6f2af3e1：[24, 2, 4] 经 (mask=0b110, extra=0) 回退命中 [8] RealmSelection Stand。
            self.request_core(None, LAYER_TOP_LEFT, &[24, 2, 4], FLAG_ENQUEUE, None);
            d
        } else {
            self.request_core(None, LAYER_TOP_LEFT, &[24, 1], FLAG_REPLACE, None)
        }
    }

    /// 屏 2 MainMenu 离屏（case `0x17` → `FUN_6f2af170`：可选关 RealmSel＋层 2 `{6,1}` f0 `cont=this, tag=0x19`）。
    pub fn leave_main_menu(&mut self, mgr: &mut GlueMgr, realm_open: bool) -> f32 {
        if realm_open {
            self.set_main_menu_realm_select(false);
        }
        self.request_core(
            Some(mgr),
            LAYER_TOP_RIGHT,
            &[6, 1],
            FLAG_REPLACE,
            Some(0x19),
        )
    }

    /// 屏 3 Options Tab 子面板开/关（`FUN_6f28c790`，全走层 1 TopLeft）。
    pub fn set_options_tab_open(&mut self, open: bool) -> f32 {
        if open {
            let d = self.request_core(None, LAYER_TOP_LEFT, &[23, 3], FLAG_REPLACE, None);
            self.request_core(None, LAYER_TOP_LEFT, &[23, 2, 4], FLAG_ENQUEUE, None);
            d
        } else {
            self.request_core(None, LAYER_TOP_LEFT, &[23, 3, 4], FLAG_REPLACE, None)
        }
    }

    /// 屏 3 Options 退场（case `0x13` → `FUN_6f28c700`：`tab==3` 层 4 `{23,1}`；否则层 1 `{23,3,4}`＋层 2 `{23,1}`，均 `cont=this, tag=0x16`）。
    pub fn leave_options(&mut self, mgr: &mut GlueMgr, tab: Option<u8>) -> f32 {
        if tab == Some(3) || tab.is_none() {
            self.request_core(Some(mgr), LAYER_CORNERS, &[23, 1], FLAG_REPLACE, Some(0x16))
        } else {
            self.request_core(None, LAYER_TOP_LEFT, &[23, 3, 4], FLAG_REPLACE, None);
            self.request_core(
                Some(mgr),
                LAYER_TOP_RIGHT,
                &[23, 1],
                FLAG_REPLACE,
                Some(0x16),
            )
        }
    }

    /// 屏 4 SinglePlayer 入场（`FUN_6f2e3b40`：无档→层 1 RealmSel(1)＋层 2 MCP；有档→层 2 SP）。
    pub fn enter_single_player(&mut self, _mgr: &mut GlueMgr, has_profile: bool) -> f32 {
        if !has_profile {
            let d1 = self.set_sp_profile_panel(true);
            let d2 = self.set_sp_right_panel(0x08);
            d1.max(d2)
        } else {
            self.set_sp_right_panel(0x0c)
        }
    }

    /// 屏 4 SinglePlayer 左侧档案板开关（`FUN_6f2af430`，层 1 TopLeft）。
    pub fn set_sp_profile_panel(&mut self, open: bool) -> f32 {
        if open {
            let d = self.request_core(None, LAYER_TOP_LEFT, &[24, 0], FLAG_REPLACE, None);
            self.request_core(None, LAYER_TOP_LEFT, &[24, 2], FLAG_ENQUEUE, None);
            d
        } else {
            self.request_core(None, LAYER_TOP_LEFT, &[24, 1], FLAG_REPLACE, None)
        }
    }

    /// 屏 4 SinglePlayer 右侧面板切形态（`FUN_6f2ec6b0`，层 2 TopRight：`code 8/0xc/0xe`）。
    pub fn set_sp_right_panel(&mut self, code: u32) -> f32 {
        match code {
            0x08 => {
                let d = self.request_core(None, LAYER_TOP_RIGHT, &[25, 0], FLAG_REPLACE, None);
                self.request_core(None, LAYER_TOP_RIGHT, &[25, 2], FLAG_ENQUEUE, None);
                d
            }
            0x0c => {
                let d = self.request_core(None, LAYER_TOP_RIGHT, &[7, 0], FLAG_REPLACE, None);
                self.request_core(None, LAYER_TOP_RIGHT, &[7, 2], FLAG_ENQUEUE, None);
                d
            }
            0x0e => {
                let d = self.request_core(None, LAYER_TOP_RIGHT, &[7, 0, 4], FLAG_REPLACE, None);
                self.request_core(None, LAYER_TOP_RIGHT, &[7, 2], FLAG_ENQUEUE, None);
                d
            }
            _ => 0.0,
        }
    }

    /// 屏 4 SinglePlayer 退场/删档回退（case `0x15`→`{25,1}`、`0x16`→`{7,1}`、`0x14`→`{7,1,4}`，层 2 TopRight）。
    pub fn leave_single_player_case(&mut self, case: u32) -> f32 {
        match case {
            0x15 => self.request_core(None, LAYER_TOP_RIGHT, &[25, 1], FLAG_REPLACE, None),
            0x16 => self.request_core(None, LAYER_TOP_RIGHT, &[7, 1], FLAG_REPLACE, None),
            0x14 => self.request_core(None, LAYER_TOP_RIGHT, &[7, 1, 4], FLAG_REPLACE, None),
            _ => 0.0,
        }
    }

    /// 屏 5 Skirmish 子面板（`FUN_6f2af6d0`，层 2 TopRight：`mode 1={8,3}→{8,2}` / `mode 0={8,3,4}`）。
    pub fn set_skirmish_subpanel(&mut self, open: bool) -> f32 {
        if open {
            let d = self.request_core(None, LAYER_TOP_RIGHT, &[8, 3], FLAG_REPLACE, None);
            self.request_core(None, LAYER_TOP_RIGHT, &[8, 2], FLAG_ENQUEUE, None);
            d
        } else {
            self.request_core(None, LAYER_TOP_RIGHT, &[8, 3, 4], FLAG_REPLACE, None)
        }
    }

    /// 屏 7 Campaign 退场 Back（`FUN_6f2ce650`, `ebx=-1`）：`SHOW(层 4, true)` 全三层＋层 4 `{0}` Birth 升回角层。
    pub fn campaign_leave_back(&mut self) -> f32 {
        self.apply_show(LayerCommand::ShowLayer {
            layer: LAYER_CORNERS,
            visible: true,
        });
        self.request_core(None, LAYER_CORNERS, &[0], FLAG_REPLACE, None)
    }

    /// 屏 7 Campaign 进战役（`FUN_6f2ce650`）：`SHOW(层 0, false)` 隐 Background 层。
    pub fn campaign_enter_mission(&mut self) {
        self.apply_show(LayerCommand::ShowLayer {
            layer: LAYER_BACKGROUND,
            visible: false,
        });
    }

    /// 非联机核心屏通用退场调度（覆盖屏 2/3/5/6/7/13/14）。
    pub fn leave_screen(&mut self, mgr: &mut GlueMgr, screen: u8) -> f32 {
        match screen {
            MM_SCREEN => self.leave_main_menu(mgr, false),
            OPTIONS_SCREEN => self.leave_options(mgr, Some(3)),
            SKIRMISH_SCREEN => {
                self.request_core(Some(mgr), LAYER_CORNERS, &[8, 1], FLAG_REPLACE, Some(3))
            }
            CUSTOM_CAMPAIGN_SCREEN => {
                self.request_core(Some(mgr), LAYER_CORNERS, &[15, 1], FLAG_REPLACE, Some(9))
            }
            CAMPAIGN_SCREEN => self.campaign_leave_back(),
            VIEW_REPLAY_SCREEN => {
                self.request_core(Some(mgr), LAYER_CORNERS, &[15, 1], FLAG_REPLACE, Some(0xa))
            }
            LOAD_SAVED_SCREEN => {
                self.request_core(Some(mgr), LAYER_CORNERS, &[15, 1], FLAG_REPLACE, Some(9))
            }
            // 局域网四屏离屏角层（E-0323⑥：8→{0xe,1}(0xd) / 9→{0xf,1}(0xa) / 10→{0xf,1}(7) / 11→{0xb,1}(0x12)）
            LM_JOIN_SCREEN => self.request_core(
                Some(mgr),
                LAYER_CORNERS,
                &[0x0e, 1],
                FLAG_REPLACE,
                Some(0x0d),
            ),
            LM_CREATE_SCREEN => self.request_core(
                Some(mgr),
                LAYER_CORNERS,
                &[0x0f, 1],
                FLAG_REPLACE,
                Some(0x0a),
            ),
            LM_LOAD_SCREEN => {
                self.request_core(Some(mgr), LAYER_CORNERS, &[0x0f, 1], FLAG_REPLACE, Some(7))
            }
            GAME_CHATROOM_SCREEN => self.request_core(
                Some(mgr),
                LAYER_CORNERS,
                &[0x0b, 1],
                FLAG_REPLACE,
                Some(0x12),
            ),
            _ => 0.0,
        }
    }

    /// 屏 9 LMCreate 右侧子面板门动（`FUN_6f2af5f0`，层 2 TopRight；E-0323③⑥）：
    /// `open=true` → `{0x12,3}` f0 → `{0xf,2}` f1；`open=false` → `{0x12,3,4}` f0。
    pub fn set_lm_create_panel_door(&mut self, open: bool) -> f32 {
        if open {
            let d = self.request_core(None, LAYER_TOP_RIGHT, &[0x12, 3], FLAG_REPLACE, None);
            self.request_core(None, LAYER_TOP_RIGHT, &[0x0f, 2], FLAG_ENQUEUE, None);
            d
        } else {
            self.request_core(None, LAYER_TOP_RIGHT, &[0x12, 3, 4], FLAG_REPLACE, None)
        }
    }

    /// 单角层队头播完处理（`FUN_6f183970`＋接续回调 `FUN_6f2aebe0` 门判）。
    ///
    /// 若该层挂有接续回调，先清精灵回调再过 `GlueMgr::fire_sequence_continuation()`，
    /// 过门返回 `Some((screen_id, tag))` 供宿主向屏槽 3 投递 `case == tag`。
    pub fn on_layer_ended(&mut self, mgr: &mut GlueMgr, layer: u8) -> Option<(u8, u32)> {
        let slot = Self::slot_index(layer)?;
        match self.queues[slot].on_sequence_ended(&self.meta[slot]) {
            QueueEndOutcome::Advanced | QueueEndOutcome::LoopReselect => {
                let prev = self.current[slot];
                let next = self.queues[slot].resolve_active(&self.meta[slot], &mut self.rng);
                self.current[slot] = next;
                if next != prev {
                    let name = if slot == 0 { "TopLeft" } else { "TopRight" };
                    println!(
                        "SEQ-CONTINUE layer={name} from={prev:?} to={next:?} depth={} (E-0306 事实⑮/㉑)",
                        self.queues[slot].depth()
                    );
                }
            }
            QueueEndOutcome::CompletedHold | QueueEndOutcome::Empty => {}
        }
        if self.continuation_layer == Some(layer) {
            self.continuation_layer = None;
            return mgr.fire_sequence_continuation();
        }
        None
    }

    /// 在窗运行期每帧同步（`menuflow/window.rs` 薄调用点）：
    /// ① 屏切换沿（离屏 7 升角层显三层→入新屏 8 非联机核心屏入场脚本）；
    /// ② 屏内子面板沿（Options Tab 切换、MainMenu RealmSelection 显隐）；
    /// ③ 两角层队头播完接续推进与接续门检查。
    pub fn frame_sync_window(
        &mut self,
        mgr: &mut GlueMgr,
        options_tab: Option<u8>,
        realm_visible: bool,
        ended: [bool; 2],
    ) -> ([FrameAction; 2], Option<(u8, u32)>) {
        let before = self.current;
        let cur_screen = mgr.current;
        let mut fired = None;

        if cur_screen != self.win_last_screen {
            let prev_screen = self.win_last_screen;
            self.win_last_screen = cur_screen;
            self.win_last_options_tab = if cur_screen == Some(OPTIONS_SCREEN) {
                options_tab
            } else {
                None
            };
            self.win_last_realm_visible = cur_screen == Some(MM_SCREEN) && realm_visible;
            if prev_screen == Some(CAMPAIGN_SCREEN) {
                self.campaign_leave_back();
            }
            if let Some(s) = cur_screen {
                // LAN 四屏入场编排（E-0325⑥ 序列已在本表；2026-12-03 局域网
                // 对版窗接入——原「联机屏 P3 后置不接」边界随 LAN 前置解锁
                // 而撤除，Battle.net 族屏仍维持后置）。
                if matches!(
                    s,
                    MM_SCREEN
                        | OPTIONS_SCREEN
                        | SINGLE_PLAYER_SCREEN
                        | SKIRMISH_SCREEN
                        | CUSTOM_CAMPAIGN_SCREEN
                        | CAMPAIGN_SCREEN
                        | VIEW_REPLAY_SCREEN
                        | LOAD_SAVED_SCREEN
                        | LM_JOIN_SCREEN
                        | LM_CREATE_SCREEN
                        | LM_LOAD_SCREEN
                        | GAME_CHATROOM_SCREEN
                ) {
                    self.enter_screen(mgr, s);
                    println!(
                        "SEQ-REQUEST screen={s} stage=screen-enter tl={:?} tr={:?} vis={:?} (E-0306 增补二事实㉓)",
                        self.current[0], self.current[1], self.layer_visible
                    );
                    return (
                        [
                            self.current[0]
                                .map(FrameAction::Switch)
                                .unwrap_or(FrameAction::Keep),
                            self.current[1]
                                .map(FrameAction::Switch)
                                .unwrap_or(FrameAction::Keep),
                        ],
                        None,
                    );
                }
            }
        } else {
            if cur_screen == Some(OPTIONS_SCREEN) && options_tab != self.win_last_options_tab {
                self.win_last_options_tab = options_tab;
                self.set_options_tab_open(options_tab.is_some_and(|t| t < 3));
            }
            if cur_screen == Some(MM_SCREEN) && realm_visible != self.win_last_realm_visible {
                self.win_last_realm_visible = realm_visible;
                self.set_main_menu_realm_select(realm_visible);
            }
            for (slot, layer) in [(0usize, LAYER_TOP_LEFT), (1usize, LAYER_TOP_RIGHT)] {
                if ended[slot] {
                    if let Some(ev) = self.on_layer_ended(mgr, layer) {
                        fired = Some(ev);
                    }
                }
            }
        }

        let actions = [0usize, 1].map(|slot| match self.current[slot] {
            Some(seq) if Some(seq) != before[slot] => FrameAction::Switch(seq),
            _ => FrameAction::Keep,
        });
        (actions, fired)
    }
}
