//! 角层按屏序列运行态（E-0306 增补节「消费契约（定稿）」第 1/2/6 条消费，
//! 2026-12-01 菜单写码窗 M9；只接屏 2 主菜单——其余屏＝事实⑱ 90 站表铺底，
//! 未接登记）。
//!
//! **证据契约**：
//! - **装载请求**＝事实⑧/契约 1：三层装载器对 TopLeft/TopRight 内容精灵请求
//!   {2}=stand、旗 0（`CORNER_STATE_ARGS=(1,0)`＝(个数, 旗)——E-0306 事实⑦⑭）；
//!   按「胶合词表命中」直接建模（不实现壳与双表——契约 1 明示帧路空表只是
//!   引擎实现的中转）⇒ 命中裸 Stand（语料 SEQS[3] [2167,2333] 0.166 s）。
//! - **屏 2 进场**＝事实⑩/契约 2（CMainMenu 槽 30→`FUN_6f2e3a50` 尾段两连发，
//!   站 0x6f2e3b04/0x6f2e3b29）：{mainmenu,birth} 旗 0（替换）→{mainmenu,stand}
//!   旗 1（入队）⇒ MainMenu Birth [2500,3500]（1 s）播完接 MainMenu Stand
//!   [3667,4667]（1 s）后钳尾保持（两序列 nonLooping=1，事实⑮）。每次进入
//!   屏 2 都发（boot 缺省入屏 2＝A4 运行期实证，同算一次进入）。
//! - **队列接续**＝事实⑮（F4/F5 真实队列体）：非循环队头播完（调用方以
//!   序列钟停活位判定）→弹队头→切新队头；队列空＝钳尾保持。
//! - **不接**：接续回调触发面（[glue+0x184] 预挂宿主未证——事实⑯）；其余屏
//!   的屏词请求（事实⑱ 铺底在库，逐屏消费归后续窗）；离开屏 2 不发任何
//!   请求（无退场站证据，角层保持离屏时刻的队列态）。
//! - **GEOA 可见集**＝契约 6：随活动序列切换（MainMenu 组下多出 G[02]–G[06]/
//!   G[08]——事实②）；采样核不在此面（[`crate::render::geoset_anim`] 现行
//!   区间内采样同口径）。

use crate::glue::seqreq::{sequence_id_set, SequenceQueue};
use crate::model::MdlxModel;

/// 主菜单屏号（事实⑩ 进场站宿主屏；boot 缺省屏＝A4 运行期实证）。
pub const MM_SCREEN: u8 = 2;

/// 角层装载请求 id（事实⑧：{2}=stand；旗 0）。
pub const LOAD_REQUEST_IDS: [u32; 1] = [2];
/// 角层装载请求旗（`CORNER_STATE_ARGS`＝(个数 1, 旗 0)）。
pub const LOAD_REQUEST_FLAG: u32 = 0;
/// 屏 2 进场请求 id（事实⑩ 站 0x6f2e3b04：{mainmenu, birth}；旗 0）。
pub const MM_ENTRY_IDS: [u32; 2] = [6, 0];
/// 屏 2 进场请求旗（替换——契约 2）。
pub const MM_ENTRY_FLAG: u32 = 0;
/// 屏 2 驻留请求 id（事实⑩ 站 0x6f2e3b29：{mainmenu, stand}；旗 1）。
pub const MM_RESIDENT_IDS: [u32; 2] = [6, 2];
/// 屏 2 驻留请求旗（入队——契约 2）。
pub const MM_RESIDENT_FLAG: u32 = 1;

/// 逐媒体序列的胶合词表 id 集（[`crate::glue::seqreq::match_sequences`] 的
/// 模型侧输入；词表外词⇒None＝不可经请求选中）。
pub fn sequence_id_sets(model: &MdlxModel) -> Vec<Option<Vec<u32>>> {
    model
        .sequences
        .iter()
        .map(|s| sequence_id_set(&s.name))
        .collect()
}

/// 一帧的序列推进裁决。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameAction {
    /// 保持当前序列（钟照常推进）。
    Keep,
    /// 切换活动序列到该媒体序列号（调用方重置序列钟与蒙皮姿态）。
    Switch(usize),
}

/// 单角层的按屏序列运行态（queue＋当前播放头＋进场沿记忆）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CornerLayerSeq {
    /// 审计标签（层名；只进日志行）。
    label: String,
    id_sets: Vec<Option<Vec<u32>>>,
    queue: SequenceQueue,
    /// 当前播放媒体序列号（None＝模型无可匹配序列——渲染侧维持 SEQS[0]）。
    pub current: Option<usize>,
    /// 上一帧所见屏号（进场沿判定）。
    last_screen: Option<u8>,
}

impl CornerLayerSeq {
    /// 建态并施加装载请求（C5：{2} 旗 0——契约 1）。命中即队头；
    /// 零命中（语料缺序列名等）⇒ `current=None`（渲染侧维持 SEQS[0] 承载）。
    pub fn new(label: impl Into<String>, id_sets: Vec<Option<Vec<u32>>>) -> Self {
        let label = label.into();
        let mut queue = SequenceQueue::new();
        let outcome = queue.submit(&LOAD_REQUEST_IDS, LOAD_REQUEST_FLAG, &id_sets);
        println!(
            "SEQ-REQUEST layer={} stage=load ids={:?} flag={} outcome={:?} head={:?} (E-0306 契约 1/事实⑧)",
            label, LOAD_REQUEST_IDS, LOAD_REQUEST_FLAG, outcome, queue.head()
        );
        Self {
            label,
            id_sets,
            current: queue.head(),
            queue,
            last_screen: None,
        }
    }

    /// 每帧序列推进：①屏 2 进场沿上发两连发（C4）；②队头播完推进（C3）。
    /// `screen`=当前屏号（None＝装配前）；`head_ended`=当前队头序列钟停活位
    /// （非循环命界——[`crate::render::SeqClock::ended`]）。
    pub fn frame_step(&mut self, screen: Option<u8>, head_ended: bool) -> FrameAction {
        // ①屏 2 进场沿（事实⑩：每次进入都发；replace Birth→enqueue Stand）。
        let entered = screen == Some(MM_SCREEN) && self.last_screen != Some(MM_SCREEN);
        self.last_screen = screen;
        if entered {
            let e = self
                .queue
                .submit(&MM_ENTRY_IDS, MM_ENTRY_FLAG, &self.id_sets);
            let r = self
                .queue
                .submit(&MM_RESIDENT_IDS, MM_RESIDENT_FLAG, &self.id_sets);
            println!(
                "SEQ-REQUEST layer={} stage=mm-entry ids={:?} flag={} outcome={:?} / ids={:?} flag={} outcome={:?} depth={} (E-0306 契约 2/事实⑩)",
                self.label,
                MM_ENTRY_IDS,
                MM_ENTRY_FLAG,
                e,
                MM_RESIDENT_IDS,
                MM_RESIDENT_FLAG,
                r,
                self.queue.depth()
            );
            if let Some(head) = self.queue.head() {
                self.current = Some(head);
                return FrameAction::Switch(head);
            }
        }
        // ②队头播完推进（事实⑮：队尾推进体；队列空＝钳尾保持不推进）。
        if head_ended {
            let prev = self.current;
            if let Some(next) = self.queue.pop_finished() {
                if Some(next) != prev {
                    self.current = Some(next);
                    println!(
                        "SEQ-CONTINUE layer={} from={:?} to={:?} depth={} (E-0306 事实⑮ Birth→Stand 接续)",
                        self.label, prev, Some(next), self.queue.depth()
                    );
                    return FrameAction::Switch(next);
                }
            }
        }
        FrameAction::Keep
    }

    /// 记录队列（审计面）。
    pub fn queue(&self) -> &SequenceQueue {
        &self.queue
    }
}
