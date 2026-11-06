//! 服务端观测面：Stats 计数器（运维/测试，全部原子无锁读）+
//! SlotLedger 会话槽台账句柄（2.6：座位事件 → VM 16 槽布局推导的读面）。

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use w3server::SessionSlots;

/// 服务端计数器（运维/测试用；全部原子，无锁读）
#[derive(Debug, Default)]
pub struct Stats {
    pub joins: AtomicU64,
    pub leaves: AtomicU64,
    /// 被拒绝的槽位申请（满员）
    pub refused: AtomicU64,
    /// 被拒绝的命令（越权/不合法的 ack_tick/过期 seq/生效期失败）
    pub rejected_cmds: AtomicU64,
    /// 生效期迟到拒绝（目标已死/越界——命令合法但落地时失效；七十一刀起
    /// 与硬拒分账：真实碰撞散开后攻击有飞行时间，mid-flight 死亡是常态）
    pub apply_late_cmds: AtomicU64,
    /// 其中"目标不可见"的拒绝（UnseenTarget）。lawful 客户端也会偶发：
    /// 依据最新帧选中的目标，在命令落地前阵亡/出雾——这是新迷雾语义下的
    /// 合法现象，与越权/配额等硬拒绝分开统计，测试各断言各的
    pub unseen_target_rejects: AtomicU64,
    /// 因下行队列满被丢弃的帧（背压信号）
    pub lagged_frames: AtomicU64,
    /// 坏帧/坏负载（超长、垃圾、非 Join 首帧）
    pub bad_frames: AtomicU64,
    /// 下行出网字节（capacity §7 批三带宽钉）：**计费口径** = 只在 sink
    /// 接受成功时计 `encode()` 载荷长（丢帧不计、滞后补发照计；write_frame
    /// 的长度前缀帧头 ~6B 不计入，占比可忽略）。含全部连接（玩家+观察位）
    /// 与全部消息形（快照/增量/聊天/拒因/终局）
    pub sent_bytes: AtomicU64,
}

impl Stats {
    pub fn get(&self, v: &AtomicU64) -> u64 {
        v.load(Ordering::Relaxed)
    }
}

/// 会话槽台账的观测句柄（2.6）：读「会话槽→VM 16 槽布局」推导。
/// 与 [`Stats`] 同款 Arc 共享——sim_loop 事件馈线写、句柄侧读快照；
/// 生产消费（喂 VM 注入）归组局刀 glue，本面只出观测
#[derive(Clone)]
pub struct SlotLedger(pub(super) Arc<Mutex<SessionSlots>>);

impl SlotLedger {
    /// 当前 16 槽布局快照（逐槽有真值；码 = common.j 常量，见 w3server）
    pub fn layout(&self) -> [w3server::SlotInfo; w3server::VM_SLOTS] {
        self.0.lock().expect("槽台账锁中毒").layout()
    }
}
